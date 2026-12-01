//! H2 (informe integral §3.4): the desktop chat retrieves pages that have OCR
//! text but no chunks (`rag/retrieval.rs`, asset legs filtered to pages without
//! chunks); the agent only read `rag_chunks`, so those pages were invisible to
//! an investigation. IMP-02 adds an opt-in lexical leg over those pages with the
//! same scope rules as the chunk legs: job collections, denylist, and never a
//! page that already has chunks.

mod common;

use entropia_agent::recuperacion::{AjustesRecuperacion, Embedder, Recuperador, Reranker};
use entropia_agent::repositorio::RepositorioSqlite;
use rusqlite::{params, Connection};

struct EmbedderFijo;
impl Embedder for EmbedderFijo {
    fn embed(&self, _: &str) -> Result<Vec<f32>, String> {
        Ok(vec![1.0, 0.0])
    }
}

struct RerankIdentidad;
impl Reranker for RerankIdentidad {
    fn rerank(&self, _: &str, docs: &[String], limite: usize) -> Result<Vec<(usize, f64)>, String> {
        Ok((0..docs.len().min(limite)).map(|i| (i, 0.0)).collect())
    }
}

const TEXTO_PAGINA: &str = "El frigorífico del puerto cerró sus puertas en abril.";

/// Adds the page-text tables the desktop schema has and the synthetic corpus
/// lacks, and seeds pages without chunks.
fn corpus_con_paginas() -> std::path::PathBuf {
    let path = common::crear_corpus_sintetico();
    let conn = Connection::open(&path).unwrap();
    conn.execute_batch(
        "CREATE TABLE extractions (id TEXT PRIMARY KEY, asset_id TEXT NOT NULL, \
           text_content TEXT NOT NULL, method TEXT NOT NULL, confidence REAL, \
           created_at INTEGER NOT NULL);
         CREATE TABLE transcriptions (id TEXT PRIMARY KEY, asset_id TEXT NOT NULL, \
           text_content TEXT, created_at INTEGER NOT NULL);
         CREATE VIRTUAL TABLE fts_items USING fts5(item_id UNINDEXED, title, metadata, \
           extracted_text, tokenize='unicode61 remove_diacritics 1');",
    )
    .unwrap();
    // item-3 (c-conflicto) has no chunks: its only page has OCR text.
    pagina(&conn, "asset-3", "item-3", TEXTO_PAGINA);
    // A page of item-1, which has chunks for another asset: it has none itself.
    // An old extraction and a newer one: the newer one is the page text.
    pagina(&conn, "asset-1b", "item-1", "versión vieja del frigorífico");
    conn.execute(
        "INSERT INTO extractions (id, asset_id, text_content, method, created_at) \
         VALUES ('ext-asset-1b-v2', 'asset-1b', 'el frigorífico, versión corregida', 'ocr', 2)",
        [],
    )
    .unwrap();
    // A page that already has chunks: the chunk legs cover it.
    pagina(
        &conn,
        "chunk-1",
        "item-1",
        "frigorífico mencionado en la página con chunks",
    );
    // Same word, outside the job scope and in a denylisted collection.
    conn.execute(
        "INSERT INTO items (id, title, collection_id, metadata, created_at, updated_at) \
         VALUES ('item-vol', 'volante', 'c-volantes', '{}', 1, 1), \
                ('item-den', 'prueba', 'c-stress222', '{}', 1, 1)",
        [],
    )
    .unwrap();
    pagina(
        &conn,
        "asset-vol",
        "item-vol",
        "volante sobre el frigorífico",
    );
    pagina(&conn, "asset-den", "item-den", "frigorífico de prueba");
    path
}

fn pagina(conn: &Connection, asset: &str, item: &str, texto: &str) {
    conn.execute(
        "INSERT OR IGNORE INTO assets (id, item_id, path, type, created_at, sort_index) \
         VALUES (?1, ?2, ?3, 'image', 1, 0)",
        params![asset, item, format!("escaneos/{asset}.jpg")],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO extractions (id, asset_id, text_content, method, created_at) \
         VALUES (?1, ?2, ?3, 'ocr', 1)",
        params![format!("ext-{asset}"), asset, texto],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO fts_items (item_id, title, metadata, extracted_text) VALUES (?1, '', '', ?2)",
        params![item, texto],
    )
    .unwrap();
}

fn ajustes(paginas: bool) -> AjustesRecuperacion {
    AjustesRecuperacion {
        paginas_sin_chunks: paginas,
        ..AjustesRecuperacion::default()
    }
}

fn recuperar(
    path: &std::path::Path,
    colecciones: &[&str],
    paginas: bool,
) -> Vec<entropia_agent::recuperacion::FragmentoRecuperado> {
    let repo = RepositorioSqlite::abrir(path.to_str().unwrap()).unwrap();
    let rec = Recuperador::con_clientes(Box::new(EmbedderFijo), Box::new(RerankIdentidad));
    let colecciones: Vec<String> = colecciones.iter().map(|c| c.to_string()).collect();
    rec.recuperar_en_colecciones_con(&repo, "frigorífico", &colecciones, 16, &ajustes(paginas))
        .fragmentos
}

#[test]
fn by_default_a_page_without_chunks_stays_out_as_before() {
    let path = corpus_con_paginas();
    let ids: Vec<String> = recuperar(&path, &["c-conflicto"], false)
        .into_iter()
        .map(|f| f.chunk_id)
        .collect();
    assert!(ids.iter().all(|id| !id.starts_with("page:")), "{ids:?}");
}

#[test]
fn with_the_page_leg_a_page_without_chunks_is_retrieved_with_its_references() {
    let path = corpus_con_paginas();
    let fragmentos = recuperar(&path, &["c-conflicto"], true);
    let pagina = fragmentos
        .iter()
        .find(|f| f.chunk_id == "page:asset-3")
        .unwrap_or_else(|| panic!("page missing: {:?}", ids(&fragmentos)));
    assert_eq!(pagina.item_id, "item-3");
    assert_eq!(pagina.asset_id, "asset-3");
    assert_eq!(pagina.collection_id, "c-conflicto");
    assert_eq!(pagina.coleccion, "Conflicto SOIP 1965-66");
    assert_eq!(pagina.item_titulo, "sin fecha");
    assert_eq!(pagina.texto, TEXTO_PAGINA);
    assert_eq!(pagina.start, 0);
    assert_eq!(pagina.end, TEXTO_PAGINA.chars().count() as i64);
}

#[test]
fn the_page_leg_reads_the_newest_text_of_the_page() {
    let path = corpus_con_paginas();
    let fragmentos = recuperar(&path, &["c-conflicto"], true);
    let pagina = fragmentos
        .iter()
        .find(|f| f.chunk_id == "page:asset-1b")
        .unwrap_or_else(|| panic!("page missing: {:?}", ids(&fragmentos)));
    assert_eq!(pagina.texto, "el frigorífico, versión corregida");
}

#[test]
fn the_page_leg_respects_scope_denylist_and_chunked_pages() {
    let path = corpus_con_paginas();
    let ids = ids(&recuperar(&path, &["c-conflicto"], true));
    assert!(
        !ids.contains(&"page:asset-vol".to_string()),
        "out of scope: {ids:?}"
    );
    assert!(
        !ids.contains(&"page:asset-den".to_string()),
        "denylisted: {ids:?}"
    );
    assert!(
        !ids.contains(&"page:chunk-1".to_string()),
        "chunked page twice: {ids:?}"
    );

    // With no collection filter the job scope is the whole (non-denylisted)
    // corpus: the out-of-scope page enters, the denylisted one never does.
    let todos = self::ids(&recuperar(&path, &[], true));
    assert!(todos.contains(&"page:asset-vol".to_string()), "{todos:?}");
    assert!(!todos.contains(&"page:asset-den".to_string()), "{todos:?}");
}

#[test]
fn a_corpus_without_page_tables_degrades_to_the_chunk_legs() {
    // The synthetic corpus has no extractions table: nothing breaks.
    let path = common::crear_corpus_sintetico();
    let repo = RepositorioSqlite::abrir(path.to_str().unwrap()).unwrap();
    let rec = Recuperador::con_clientes(Box::new(EmbedderFijo), Box::new(RerankIdentidad));
    let r = rec.recuperar_en_colecciones_con(
        &repo,
        "huelga",
        &["c-conflicto".to_string()],
        16,
        &ajustes(true),
    );
    assert!(r.fragmentos.iter().any(|f| f.chunk_id == "chunk-1"));
}

fn ids(f: &[entropia_agent::recuperacion::FragmentoRecuperado]) -> Vec<String> {
    f.iter().map(|f| f.chunk_id.clone()).collect()
}
