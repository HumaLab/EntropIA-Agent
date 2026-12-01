//! H3 (informe integral §3.5): the desktop chat restricts its chunk legs to
//! the effective embedding space (`embedding_model`, `embedding_contract`,
//! dimensions). The agent embedded every query with BGE-M3 and compared it
//! with every stored vector, whatever space it came from: with a non-canonical
//! embedding model configured, a cosine between two different spaces ranked
//! chunks at random, silently.

mod common;

use entropia_agent::recuperacion::{Embedder, EspacioEmbedding, Recuperador, Reranker};
use entropia_agent::repositorio::RepositorioSqlite;
use rusqlite::{params, Connection};

/// Query embedder of a declared space: the one the synthetic corpus uses.
struct EmbedderDeEspacio(Option<EspacioEmbedding>);
impl Embedder for EmbedderDeEspacio {
    fn embed(&self, _: &str) -> Result<Vec<f32>, String> {
        Ok(vec![1.0, 0.0])
    }
    fn espacio(&self) -> Option<EspacioEmbedding> {
        self.0.clone()
    }
}

struct RerankIdentidad;
impl Reranker for RerankIdentidad {
    fn rerank(&self, _: &str, docs: &[String], limite: usize) -> Result<Vec<(usize, f64)>, String> {
        Ok((0..docs.len().min(limite)).map(|i| (i, 0.0)).collect())
    }
}

fn espacio_del_corpus() -> EspacioEmbedding {
    EspacioEmbedding {
        modelo: "bge-m3".into(),
        contrato: "test".into(),
    }
}

/// A chunk of the job scope embedded in another space, with the very same
/// vector as the query and no word in common with it.
fn corpus_con_chunk_ajeno() -> std::path::PathBuf {
    let path = common::crear_corpus_sintetico();
    let conn = Connection::open(&path).unwrap();
    let emb: Vec<u8> = vec![0x00, 0x00, 0x80, 0x3F, 0x00, 0x00, 0x00, 0x00];
    conn.execute(
        "INSERT INTO rag_chunks (id, asset_id, item_id, source_kind, source_id, \
         chunk_ordinal, text_content, start_char, end_char, source_text_hash, \
         chunking_contract, embedding, embedding_model, embedding_contract, dimensions) \
         VALUES ('chunk-ajeno', 'chunk-ajeno', 'item-3', 'transcription', 'src', 0, \
                 'acta de otra cosa', 0, 100, 'hash', 'test', ?1, 'otro/modelo', \
                 'otro-contrato', 1024)",
        params![emb],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO rag_chunks_fts (chunk_id, text_content) VALUES ('chunk-ajeno', 'acta de otra cosa')",
        [],
    )
    .unwrap();
    path
}

fn recuperar(
    path: &std::path::Path,
    espacio: Option<EspacioEmbedding>,
    consulta: &str,
) -> entropia_agent::recuperacion::Recuperacion {
    let repo = RepositorioSqlite::abrir(path.to_str().unwrap()).unwrap();
    let rec = Recuperador::con_clientes(
        Box::new(EmbedderDeEspacio(espacio)),
        Box::new(RerankIdentidad),
    );
    rec.recuperar_en_colecciones(&repo, consulta, &["c-conflicto".to_string()], 16)
}

#[test]
fn a_chunk_from_another_embedding_space_never_enters_the_vector_leg() {
    let path = corpus_con_chunk_ajeno();
    let r = recuperar(&path, Some(espacio_del_corpus()), "pesca");
    let ids: Vec<&str> = r.fragmentos.iter().map(|f| f.chunk_id.as_str()).collect();
    assert!(!ids.contains(&"chunk-ajeno"), "{ids:?}");
    assert!(ids.contains(&"chunk-1"), "{ids:?}");
    let degradacion = r.degradacion.unwrap_or_default();
    assert!(
        degradacion.contains("otro espacio de embeddings"),
        "the exclusion must be declared: {degradacion}"
    );
}

#[test]
fn a_chunk_from_another_space_is_still_found_by_its_words() {
    let path = corpus_con_chunk_ajeno();
    let r = recuperar(&path, Some(espacio_del_corpus()), "acta");
    assert!(r.fragmentos.iter().any(|f| f.chunk_id == "chunk-ajeno"));
}

#[test]
fn a_corpus_entirely_in_the_query_space_declares_nothing() {
    let path = common::crear_corpus_sintetico();
    let r = recuperar(&path, Some(espacio_del_corpus()), "huelga");
    assert_eq!(r.degradacion, None);
}
