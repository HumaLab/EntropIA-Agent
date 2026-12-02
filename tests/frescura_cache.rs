//! H1 (informe integral, §3.3): the retriever caches the corpus once per
//! process, and the desktop reuses one retriever per credential for its whole
//! lifetime. These tests mutate the corpus *without* rebuilding the retriever,
//! exactly as the desktop does between two research steps, and check that the
//! next retrieval sees the corpus as it is now: in both legs (lexical FTS5 and
//! vector), by id *and* by content.

mod common;

use entropia_agent::recuperacion::{Embedder, Recuperador, Reranker};
use entropia_agent::repositorio::RepositorioSqlite;
use rusqlite::{params, Connection};

/// Every chunk in the synthetic corpus has the embedding [1.0, 0.0]; the
/// query gets the same vector, so the vector leg returns every chunk in scope.
struct EmbedderFijo;
impl Embedder for EmbedderFijo {
    fn embed(&self, _: &str) -> Result<Vec<f32>, String> {
        Ok(vec![1.0, 0.0])
    }
}

/// Keeps the fused order: the test is about which chunks arrive, not their rank.
struct RerankIdentidad;
impl Reranker for RerankIdentidad {
    fn rerank(&self, _: &str, docs: &[String], limite: usize) -> Result<Vec<(usize, f64)>, String> {
        Ok((0..docs.len().min(limite)).map(|i| (i, 0.0)).collect())
    }
}

fn recuperador() -> Recuperador {
    Recuperador::con_clientes(Box::new(EmbedderFijo), Box::new(RerankIdentidad))
}

const RECORTE: &str = "c-conflicto";

fn recuperar(rec: &Recuperador, path: &std::path::Path, consulta: &str) -> Vec<(String, String)> {
    // A fresh connection per step, as the desktop opens one per request.
    let repo = RepositorioSqlite::abrir(path.to_str().unwrap()).unwrap();
    recuperar_con(rec, &repo, consulta)
}

/// Same-connection retrieval: the `data_version` shortcut must still see
/// foreign commits made through another connection between two queries.
fn recuperar_con(
    rec: &Recuperador,
    repo: &RepositorioSqlite,
    consulta: &str,
) -> Vec<(String, String)> {
    rec.recuperar_en_colecciones(repo, consulta, &[RECORTE.to_string()], 16)
        .fragmentos
        .into_iter()
        .map(|f| (f.chunk_id, f.texto))
        .collect()
}

fn insertar_chunk(conn: &Connection, id: &str, item: &str, texto: &str) {
    let emb: Vec<u8> = vec![0x00, 0x00, 0x80, 0x3F, 0x00, 0x00, 0x00, 0x00];
    conn.execute(
        "INSERT INTO rag_chunks (id, asset_id, item_id, source_kind, source_id, \
         chunk_ordinal, text_content, start_char, end_char, source_text_hash, \
         chunking_contract, embedding, embedding_model, embedding_contract, dimensions) \
         VALUES (?1, ?1, ?2, 'transcription', 'src', 0, ?3, 0, 100, 'hash', \
                 'test', ?4, 'bge-m3', 'test', 1024)",
        params![id, item, texto, emb],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO rag_chunks_fts (chunk_id, text_content) VALUES (?1, ?2)",
        params![id, texto],
    )
    .unwrap();
}

/// The desktop never updates a chunk in place: it deletes the chunk and
/// inserts it again (`processing/embedding.rs`). This mirrors that.
fn borrar_chunk(conn: &Connection, id: &str) {
    conn.execute("DELETE FROM rag_chunks WHERE id = ?1", params![id])
        .unwrap();
    conn.execute(
        "DELETE FROM rag_chunks_fts WHERE chunk_id = ?1",
        params![id],
    )
    .unwrap();
}

#[test]
fn a_chunk_added_after_the_first_query_is_retrieved_without_restart() {
    let path = common::crear_corpus_sintetico();
    let rec = recuperador();
    let antes = recuperar(&rec, &path, "salmonera");
    assert!(antes.iter().all(|(id, _)| id != "chunk-nuevo"));

    let conn = Connection::open(&path).unwrap();
    insertar_chunk(
        &conn,
        "chunk-nuevo",
        "item-3",
        "la salmonera cerró sus puertas",
    );

    let despues = recuperar(&rec, &path, "salmonera");
    assert!(
        despues.iter().any(|(id, _)| id == "chunk-nuevo"),
        "the new chunk must reach the results: {despues:?}"
    );
}

#[test]
fn an_edited_chunk_is_returned_with_its_current_text() {
    let path = common::crear_corpus_sintetico();
    let rec = recuperador();
    let antes = recuperar(&rec, &path, "huelga");
    assert!(antes
        .iter()
        .any(|(id, t)| id == "chunk-1" && t == "huelga general de la pesca en marzo"));

    // OCR correction: same id, new text.
    let conn = Connection::open(&path).unwrap();
    borrar_chunk(&conn, "chunk-1");
    insertar_chunk(
        &conn,
        "chunk-1",
        "item-1",
        "huelga general de la pesca en abril",
    );

    let despues = recuperar(&rec, &path, "huelga");
    let texto = despues
        .iter()
        .find(|(id, _)| id == "chunk-1")
        .map(|(_, t)| t.as_str());
    assert_eq!(texto, Some("huelga general de la pesca en abril"));
}

#[test]
fn a_deleted_chunk_is_never_retrieved_again() {
    let path = common::crear_corpus_sintetico();
    let rec = recuperador();
    let antes = recuperar(&rec, &path, "asamblea");
    assert!(antes.iter().any(|(id, _)| id == "chunk-2"));

    let conn = Connection::open(&path).unwrap();
    borrar_chunk(&conn, "chunk-2");

    let despues = recuperar(&rec, &path, "asamblea");
    assert!(
        despues.iter().all(|(id, _)| id != "chunk-2"),
        "a deleted chunk came back through the vector leg: {despues:?}"
    );
}

#[test]
fn a_chunk_moved_to_another_collection_leaves_the_old_scope() {
    let path = common::crear_corpus_sintetico();
    let rec = recuperador();
    assert!(recuperar(&rec, &path, "asamblea")
        .iter()
        .any(|(id, _)| id == "chunk-2"));

    let conn = Connection::open(&path).unwrap();
    conn.execute(
        "UPDATE items SET collection_id = 'c-volantes' WHERE id = 'item-2'",
        [],
    )
    .unwrap();

    let despues = recuperar(&rec, &path, "asamblea");
    assert!(
        despues.iter().all(|(id, _)| id != "chunk-2"),
        "a chunk outside the job's collections was retrieved: {despues:?}"
    );
}

#[test]
fn every_retrieval_reports_the_corpus_revision_it_saw() {
    let path = common::crear_corpus_sintetico();
    let rec = recuperador();
    let repo = RepositorioSqlite::abrir(path.to_str().unwrap()).unwrap();
    let r1 = rec
        .recuperar_en_colecciones(&repo, "huelga", &[RECORTE.to_string()], 16)
        .revision_corpus;
    let r2 = rec
        .recuperar_en_colecciones(&repo, "paro", &[RECORTE.to_string()], 16)
        .revision_corpus;
    assert!(r1.is_some());
    assert_eq!(r1, r2, "an unchanged corpus keeps its revision");

    let conn = Connection::open(&path).unwrap();
    insertar_chunk(&conn, "chunk-nuevo", "item-3", "texto nuevo");
    let r3 = rec
        .recuperar_en_colecciones(&repo, "huelga", &[RECORTE.to_string()], 16)
        .revision_corpus;
    assert_ne!(r1, r3, "a mutated corpus must report a new revision");
}

/// Same-connection freshness: a foreign insert, edit (delete + insert, as
/// the desktop does), and delete between two queries on the SAME
/// `RepositorioSqlite` are reflected in the retrieved chunks at once — the
/// `data_version` shortcut must never serve a stale corpus.
#[test]
fn same_connection_sees_foreign_insert_edit_and_delete_at_once() {
    let path = common::crear_corpus_sintetico();
    let rec = recuperador();
    let repo = RepositorioSqlite::abrir(path.to_str().unwrap()).unwrap();

    let antes = recuperar_con(&rec, &repo, "salmonera");
    assert!(antes.iter().all(|(id, _)| id != "chunk-nuevo"));

    // Foreign insert: visible in the next query on the same connection.
    let conn = Connection::open(&path).unwrap();
    insertar_chunk(&conn, "chunk-nuevo", "item-3", "la salmonera cerró sus puertas");
    let despues = recuperar_con(&rec, &repo, "salmonera");
    assert!(
        despues.iter().any(|(id, _)| id == "chunk-nuevo"),
        "the new chunk must reach the results: {despues:?}"
    );

    // Foreign edit (OCR correction): the current text arrives, not the old.
    borrar_chunk(&conn, "chunk-1");
    insertar_chunk(&conn, "chunk-1", "item-1", "huelga general de la pesca en abril");
    let editado = recuperar_con(&rec, &repo, "huelga");
    let texto = editado
        .iter()
        .find(|(id, _)| id == "chunk-1")
        .map(|(_, t)| t.as_str());
    assert_eq!(texto, Some("huelga general de la pesca en abril"));

    // Foreign delete: never retrieved again on the same connection.
    borrar_chunk(&conn, "chunk-2");
    let borrado = recuperar_con(&rec, &repo, "asamblea");
    assert!(
        borrado.iter().all(|(id, _)| id != "chunk-2"),
        "a deleted chunk came back through the vector leg: {borrado:?}"
    );
}
