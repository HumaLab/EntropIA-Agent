//! E6 critical case (informe integral §4): two sources from different periods
//! that describe different states are a change over time, not a factual
//! contradiction. The verifier can only tell them apart if it sees when each
//! document was written: the date has to reach the model with the quote, and
//! the protocol has to say what to do with it.

use std::cell::RefCell;

use entropia_agent::cliente_llm::{ClienteLlm, TurnoAgente};
use entropia_agent::verificador::{EvidenciaConTexto, ModoVerificacion, Verificador};
use serde_json::Value;

/// Records what the verifier sends and answers a fixed verdict.
struct Capturador {
    mensajes: RefCell<Vec<Value>>,
}
impl ClienteLlm for Capturador {
    fn turno_agente(&self, m: &[Value], _: &[Value]) -> Result<TurnoAgente, String> {
        *self.mensajes.borrow_mut() = m.to_vec();
        Ok(TurnoAgente::Texto(
            r#"{"estado":"partially_supported","rationale":"cambio en el tiempo","error_kind":"era_conflict"}"#
                .into(),
        ))
    }
    fn modelo(&self) -> &str {
        "capturador"
    }
}

fn evidencia(id: &str, texto: &str, fecha: Option<&str>) -> EvidenciaConTexto {
    EvidenciaConTexto {
        id: id.into(),
        quote: texto.into(),
        span_start: 0,
        span_end: texto.chars().count() as i64,
        texto_fuente: texto.into(),
        relacion: "supports".into(),
        fecha: fecha.map(str::to_string),
    }
}

#[test]
fn the_verifier_sees_each_document_date_and_the_temporal_rule() {
    let llm = Capturador {
        mensajes: RefCell::new(Vec::new()),
    };
    let r = Verificador::nuevo(&llm)
        .verificar(
            "El sindicato estaba en huelga",
            &[
                evidencia("ev-1", "el sindicato declaró la huelga", Some("1965-03-17")),
                evidencia("ev-2", "el sindicato levantó la huelga", Some("1966-01")),
                evidencia("ev-3", "el sindicato y la huelga", None),
            ],
            ModoVerificacion::Factual,
            None,
        )
        .unwrap();
    assert_eq!(r.error_kind.as_deref(), Some("era_conflict"));

    let mensajes = llm.mensajes.borrow();
    let sistema = mensajes[0]["content"].as_str().unwrap();
    let usuario = mensajes[1]["content"].as_str().unwrap();
    assert!(
        usuario.contains("[ev-1] (documento fechado: 1965-03-17)"),
        "{usuario}"
    );
    assert!(
        usuario.contains("[ev-2] (documento fechado: 1966-01)"),
        "{usuario}"
    );
    // Undated evidence is sent as before, without an invented date.
    assert!(usuario.contains("[ev-3]\n"), "{usuario}");
    assert!(
        sistema.contains("cambio en el tiempo, no una contradicción"),
        "{sistema}"
    );
    assert!(sistema.contains("era_conflict"), "{sistema}");
}
