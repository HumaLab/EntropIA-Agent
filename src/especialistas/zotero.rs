//! Consulta a la API local de Zotero (PLAN §6.4, Modo 2, Fase 3).
//!
//! Read-only sobre `localhost:23119`, con **degradación elegante**: si Zotero
//! no está abierto, la consulta devuelve un error claro y el flujo continúa sin
//! bibliografía de Zotero (reportándolo). Los items de Zotero son fuentes de
//! **clase 3** (provenance, §3).

use std::sync::OnceLock;
use std::time::Duration;

use serde_json::Value;

/// URL por defecto de la API local de Zotero (solo lectura).
pub const ZOTERO_API_DEFAULT: &str = "http://127.0.0.1:23119/api/users/0/items";

/// Cliente HTTP compartido con keep-alive: reutiliza la misma conexión TCP
/// entre consultas consecutivas en vez de construir un cliente por llamado.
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
            .timeout(Duration::from_secs(3))
            .build()
            .map_err(|e| format!("Zotero: no se pudo crear el cliente: {e}"))
    })
}

/// Un item de la biblioteca de Zotero.
#[derive(Debug, Clone)]
pub struct ItemZotero {
    pub key: String,
    pub item_type: String,
    pub title: String,
    pub creators: Vec<String>,
    pub date: Option<String>,
    pub doi: Option<String>,
}

/// Consulta la biblioteca local de Zotero por texto.
///
/// Degradación elegante: si Zotero no responde (no está abierto), devuelve un
/// error que describe el estado y permite seguir sin la bibliografía.
pub fn consultar(api_url: &str, query: &str) -> Result<Vec<ItemZotero>, String> {
    let client = cliente()?;
    let url = format!("{api_url}?q={}", urlencode(query));
    let response = client.get(&url).send().map_err(|e| {
        format!(
            "Zotero no está abierto ({e}). Degradación elegante: se continúa sin bibliografía de Zotero."
        )
    })?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("Zotero devolvió el estado {status}."));
    }
    let texto = response
        .text()
        .map_err(|e| format!("Zotero: respuesta ilegible: {e}"))?;
    parse_items(&texto)
}

/// Parsea la respuesta JSON de la API de Zotero (`items`).
///
/// La API local devuelve un arreglo de items con `key` y `data` (título,
/// itemType, creators, date, DOI).
pub fn parse_items(json: &str) -> Result<Vec<ItemZotero>, String> {
    let valor: Value =
        serde_json::from_str(json).map_err(|e| format!("Zotero: JSON inválido: {e}"))?;
    let items = valor
        .as_array()
        .ok_or_else(|| "Zotero: la respuesta no es un arreglo de items.".to_string())?;
    let mut out = Vec::new();
    for item in items {
        let data = item.get("data").unwrap_or(item);
        let title = data["title"].as_str().unwrap_or("").to_string();
        let item_type = data["itemType"].as_str().unwrap_or("").to_string();
        let key = item["key"].as_str().unwrap_or("").to_string();
        if title.is_empty() && key.is_empty() {
            continue;
        }
        let creators: Vec<String> = data["creators"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|c| {
                        let nombre = c["firstName"].as_str().unwrap_or("");
                        let apellido = c["lastName"].as_str().unwrap_or("");
                        let completo = format!("{} {}", nombre, apellido).trim().to_string();
                        if completo.is_empty() {
                            None
                        } else {
                            Some(completo)
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        out.push(ItemZotero {
            key,
            item_type,
            title,
            creators,
            date: data["date"].as_str().map(|s| s.to_string()),
            doi: data["DOI"].as_str().map(|s| s.to_string()),
        });
    }
    Ok(out)
}

/// Percent-encode mínimo para el query de la URL (espacios y caracteres de
/// riesgo).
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
    fn parsea_items_de_la_api_local() {
        let json = r#"[
          {"key":"ABCD1234","data":{"itemType":"journalArticle","title":"La pesca en Mar del Plata","creators":[{"firstName":"Ana","lastName":"González"},{"lastName":"Pérez"}],"date":"1985-04-01","DOI":"10.1000/xyz"}},
          {"key":"EFGH5678","data":{"itemType":"book","title":"Historia del SOIP","creators":[],"date":"1990"}}
        ]"#;
        let items = parse_items(json).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].key, "ABCD1234");
        assert_eq!(items[0].title, "La pesca en Mar del Plata");
        assert_eq!(items[0].creators, vec!["Ana González", " Pérez".trim()]);
        assert_eq!(items[0].doi.as_deref(), Some("10.1000/xyz"));
        assert_eq!(items[1].item_type, "book");
    }

    #[test]
    fn json_invalido_devuelve_error() {
        assert!(parse_items("no es json").is_err());
    }

    #[test]
    fn degradacion_elegante_cuando_zotero_no_esta_abierto() {
        // Puerto 9 (discard): la conexión se rechaza rápido.
        let err = consultar("http://127.0.0.1:9/api/users/0/items", "huelga").unwrap_err();
        assert!(
            err.contains("Zotero no está abierto"),
            "el error debe describir la degradación: {err}"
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
        (format!("http://{addr}/api/users/0/items"), aceptadas, handle)
    }

    #[test]
    fn llamadas_consecutivas_reutilizan_una_sola_conexion_keep_alive() {
        use std::sync::atomic::Ordering;

        let resp = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nContent-Type: application/json\r\nConnection: keep-alive\r\n\r\n[]";
        let (base, aceptadas, srv) = servidor_local(resp, 2);
        consultar(&base, "huelga").unwrap();
        consultar(&base, "paro").unwrap();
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
        let err = consultar(&base, "huelga").unwrap_err();
        srv.join().unwrap();
        assert!(
            err.starts_with("Zotero devolvió el estado"),
            "prefijo exacto de estado: {err}"
        );
    }

    #[test]
    fn json_invalido_en_consulta_conserva_el_prefijo() {
        let resp = "HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\nno es json";
        let (base, _, srv) = servidor_local(resp, 1);
        let err = consultar(&base, "huelga").unwrap_err();
        srv.join().unwrap();
        assert!(
            err.starts_with("Zotero: JSON inválido"),
            "prefijo exacto de JSON: {err}"
        );
    }
}
