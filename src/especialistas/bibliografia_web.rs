//! Búsqueda bibliográfica web (PLAN §6.4, Modo 2, Fase 3).
//!
//! OpenAlex/CrossRef devuelven **metadata estructurada** (Crossref es una API
//! de metadata, no de contenido). El full text se recupera desde la fuente
//! original respetando acceso y licencia; si el texto no es accesible, la
//! evidencia queda `unverifiable` (§6.1, §11#8). Las obras externas son
//! fuentes de **clase 4** (provenance, §3).

use std::sync::OnceLock;
use std::time::Duration;

use serde_json::Value;

/// Una obra bibliográfica con metadata estructurada.
#[derive(Debug, Clone)]
pub struct Obra {
    pub titulo: String,
    pub autores: Vec<String>,
    pub anio: Option<i64>,
    pub doi: Option<String>,
    pub fuente: String,
    pub open_access: bool,
}

/// Cliente HTTP compartido con keep-alive: reutiliza la misma conexión TCP
/// entre búsquedas consecutivas en vez de construir un cliente por llamado.
static CLIENTE: OnceLock<reqwest::blocking::Client> = OnceLock::new();

/// Devuelve el cliente compartido, construyéndolo una sola vez.
///
/// Un fallo de construcción no queda cacheado: el próximo llamado reintenta
/// construirlo (solo `get()`, `build()?` y `get_or_init`, sin APIs inestables).
fn obtener_o_construir<T, E>(
    celda: &OnceLock<T>,
    construir: impl FnOnce() -> Result<T, E>,
) -> Result<&T, E> {
    if let Some(valor) = celda.get() {
        return Ok(valor);
    }
    let construido = construir()?;
    Ok(celda.get_or_init(|| construido))
}

fn cliente() -> Result<&'static reqwest::blocking::Client, String> {
    obtener_o_construir(&CLIENTE, || {
        reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(|e| format!("OpenAlex: no se pudo crear el cliente: {e}"))
    })
}

/// Busca metadata estructurada en OpenAlex.
pub fn buscar_openalex(query: &str) -> Result<Vec<Obra>, String> {
    buscar_openalex_en("https://api.openalex.org", query)
}

/// Variante testeable contra un servidor local: misma ruta de cliente que
/// `buscar_openalex`, parametrizando la URL base (sin red externa en tests).
fn buscar_openalex_en(base_url: &str, query: &str) -> Result<Vec<Obra>, String> {
    let client = cliente()?;
    let url = format!("{base_url}/works?search={}&per-page=5", urlencode(query));
    let response = client
        .get(&url)
        .send()
        .map_err(|e| format!("OpenAlex no respondió ({e}): se continúa sin bibliografía web."))?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("OpenAlex devolvió el estado {status}."));
    }
    let texto = response
        .text()
        .map_err(|e| format!("OpenAlex: respuesta ilegible: {e}"))?;
    parse_openalex(&texto)
}

/// Parsea la respuesta de `api.openalex.org/works`.
pub fn parse_openalex(json: &str) -> Result<Vec<Obra>, String> {
    let valor: Value =
        serde_json::from_str(json).map_err(|e| format!("OpenAlex: JSON inválido: {e}"))?;
    let results = valor
        .get("results")
        .and_then(|r| r.as_array())
        .ok_or_else(|| "OpenAlex: respuesta sin «results».".to_string())?;
    let mut out = Vec::new();
    for r in results {
        let titulo = r["title"].as_str().unwrap_or("").to_string();
        if titulo.is_empty() {
            continue;
        }
        let autores: Vec<String> = r["authorships"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|a| a["author"]["display_name"].as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        let anio = r["publication_year"].as_i64();
        let doi = r["doi"].as_str().map(|s| s.to_string());
        let open_access = r["open_access"]["is_oa"].as_bool().unwrap_or(false);
        out.push(Obra {
            titulo,
            autores,
            anio,
            doi,
            fuente: "openalex".into(),
            open_access,
        });
    }
    Ok(out)
}

/// El texto completo solo es accesible si la obra es open access (OpenAlex lo
/// reporta). Si no lo es, la evidencia queda `unverifiable` y se eleva al
/// historiador (PLAN §11#8): no se elude la licencia.
pub fn texto_accesible(obra: &Obra) -> bool {
    obra.open_access
}

fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b' ' => out.push_str("%20"),
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsea_works_de_openalex() {
        let json = r#"{
          "results": [
            {"title":"La conflictividad obrera en Mar del Plata","publication_year":2020,
             "doi":"https://doi.org/10.1000/abc","open_access":{"is_oa":true},
             "authorships":[{"author":{"display_name":"María López"}}]},
            {"title":"Sin texto abierto","publication_year":1990,"open_access":{"is_oa":false},
             "authorships":[]}
          ]
        }"#;
        let obras = parse_openalex(json).unwrap();
        assert_eq!(obras.len(), 2);
        assert_eq!(obras[0].titulo, "La conflictividad obrera en Mar del Plata");
        assert!(obras[0].open_access);
        assert_eq!(obras[0].doi.as_deref(), Some("https://doi.org/10.1000/abc"));
        assert!(!obras[1].open_access);
    }

    #[test]
    fn el_texto_inaccesible_queda_unverifiable() {
        let obra = Obra {
            titulo: "Sin acceso".into(),
            autores: vec![],
            anio: Some(1990),
            doi: Some("10.1000/xyz".into()),
            fuente: "openalex".into(),
            open_access: false,
        };
        assert!(!texto_accesible(&obra));
    }

    #[test]
    fn degradacion_sin_red() {
        // API inexistente (puerto cerrado): el flujo continúa reportando la
        // degradación en vez de fallar la investigación.
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_millis(500))
            .build()
            .unwrap();
        let res = client.get("http://127.0.0.1:9/works?search=x").send();
        assert!(res.is_err());
    }

    #[test]
    fn degradacion_en_puerto_cerrado_conserva_el_prefijo() {
        let err = buscar_openalex_en("http://127.0.0.1:9", "huelga").unwrap_err();
        assert!(
            err.starts_with("OpenAlex no respondió"),
            "prefijo exacto de degradación: {err}"
        );
    }

    fn servidor_local(
        respuesta: &'static str,
        peticiones: usize,
    ) -> (
        String,
        std::sync::Arc<std::sync::atomic::AtomicUsize>,
        std::thread::JoinHandle<()>,
    ) {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::{
            atomic::{AtomicUsize, Ordering},
            Arc,
        };

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let aceptadas = Arc::new(AtomicUsize::new(0));
        let aceptadas_srv = Arc::clone(&aceptadas);
        let handle = std::thread::spawn(move || {
            let mut servidas = 0;
            while servidas < peticiones {
                let Ok((mut s, _)) = listener.accept() else {
                    break;
                };
                aceptadas_srv.fetch_add(1, Ordering::SeqCst);
                s.set_read_timeout(Some(Duration::from_secs(5))).ok();
                while servidas < peticiones {
                    let mut req = Vec::new();
                    let mut chunk = [0u8; 512];
                    while !req.windows(4).any(|w| w == b"\r\n\r\n") {
                        match s.read(&mut chunk) {
                            Ok(0) | Err(_) => break,
                            Ok(n) => req.extend_from_slice(&chunk[..n]),
                        }
                    }
                    if req.is_empty() {
                        break;
                    }
                    if s.write_all(respuesta.as_bytes()).is_err() || s.flush().is_err() {
                        break;
                    }
                    servidas += 1;
                }
            }
        });
        (format!("http://{addr}"), aceptadas, handle)
    }

    #[test]
    fn llamadas_consecutivas_reutilizan_una_sola_conexion_keep_alive() {
        use std::sync::atomic::Ordering;

        let resp = "HTTP/1.1 200 OK\r\nContent-Length: 14\r\nContent-Type: application/json\r\nConnection: keep-alive\r\n\r\n{\"results\":[]}";
        let (base, aceptadas, srv) = servidor_local(resp, 2);
        buscar_openalex_en(&base, "huelga").unwrap();
        buscar_openalex_en(&base, "paro").unwrap();
        srv.join().unwrap();
        assert_eq!(
            aceptadas.load(Ordering::SeqCst),
            1,
            "dos consultas consecutivas deben reutilizar una sola conexión keep-alive"
        );
    }

    #[test]
    fn inicializacion_fallible_reintenta_sin_cachear_el_error() {
        let celda: OnceLock<String> = OnceLock::new();
        let mut intentos = 0;
        let r1 = obtener_o_construir(&celda, || {
            intentos += 1;
            Err::<String, _>("boom".to_string())
        });
        assert!(r1.is_err());
        assert!(celda.get().is_none(), "un build fallido no debe cachearse");

        let r2 = obtener_o_construir(&celda, || {
            intentos += 1;
            Ok::<_, String>("cliente".to_string())
        })
        .unwrap();
        let puntero = r2 as *const String;

        let r3 = obtener_o_construir(&celda, || {
            intentos += 1;
            Ok::<_, String>("otro".to_string())
        })
        .unwrap();
        assert_eq!(r3 as *const String, puntero);
        assert_eq!(intentos, 2, "tras el primer Ok reutiliza sin reconstruir");
    }

    #[test]
    fn error_http_conserva_el_prefijo_de_estado() {
        let resp = "HTTP/1.1 500 Internal Server Error\r\nContent-Length: 5\r\nConnection: close\r\n\r\nerror";
        let (base, _, srv) = servidor_local(resp, 1);
        let err = buscar_openalex_en(&base, "huelga").unwrap_err();
        srv.join().unwrap();
        assert!(
            err.starts_with("OpenAlex devolvió el estado"),
            "prefijo exacto de estado: {err}"
        );
    }

    #[test]
    fn json_invalido_en_consulta_conserva_el_prefijo() {
        let resp = "HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\nno es json";
        let (base, _, srv) = servidor_local(resp, 1);
        let err = buscar_openalex_en(&base, "huelga").unwrap_err();
        srv.join().unwrap();
        assert!(
            err.starts_with("OpenAlex: JSON inválido"),
            "prefijo exacto de JSON: {err}"
        );
    }
}
