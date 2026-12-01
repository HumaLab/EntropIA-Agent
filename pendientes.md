# Pendientes de EntropIA-Agent

Revisado contra el código el 2026-12-01. Reemplaza a `PLAN.md`, `plan-agent.md` y la
versión anterior de este archivo: todo lo que ellos pedían y ya está hecho quedó fuera.
Los tres siguen en la historia de git (`git show f5d7454:PLAN.md`) para quien quiera el
razonamiento original.

## 1. Pendientes

### 1.1 El bench todavía no puede decidir nada

Varias decisiones esperan una medición (§2), y el bench no está en condiciones de darla:

- El banco tiene 32 preguntas (`bench/preguntas.json`); la meta era 50–100.
- `bench/candidatas/tanda-3.json` (10 preguntas) espera la revisión del historiador.
- `claim_support` nunca se llena: nadie llama a `con_soporte` (`src/bench.rs:88`).
- `answer_quality` es siempre `None` (`src/bench.rs:170`).

Listo cuando: el banco está revisado, las cuatro métricas tienen valor y una corrida
deja resultados en `bench/resultados/` que alcanzan para cerrar al menos una decisión de §2.

### 1.2 Aceptación de la integración en Pro

La página de investigación se aceptó con backend real en Lite (las dos pasadas
verificadas en `estado.sqlite` el 2026-09-14). La variante Pro quedó postergada. No se
cierra con tests: necesita una corrida en Pro sobre un perfil de desarrollo.

### 1.3 Reconstruir un trabajo desde sus artefactos sin el modelo

Es un criterio de la Fase 6 sin test propio: hoy solo lo cubre la corrida de reinicio
en Lite. Falta un test que borre el estado en memoria y retome un trabajo leyendo solo
sus artefactos, sin llamar al modelo.

### 1.4 Texto completo en el Modo 2

Cuando una obra no tiene texto completo, la afirmación queda `unverifiable` y se escala.
No hay ruta de acceso abierto (Unpaywall u otra) en `src/`.

### 1.5 Experimentos del informe integral con corpus real

Los mecanismos para medir están (revisión del corpus por consulta, `retrieval_unit`,
fechas al verificador, `paginas_sin_chunks`), pero E1–E7 no se corrieron: piden una
copia del archivo en un perfil de desarrollo y claves de API. Detalle en
`EntropIA-Pro-Lite/odd/reports/informe-integral-rag-2026-12.md`.

## 2. Decisiones abiertas

Ninguna bloquea el trabajo actual. Las marcadas con *bench* se deciden con §1.1.

| Decisión | Hoy |
|---|---|
| Tope de búsquedas de `trayectorias` (*bench*) | 30, provisional (`src/perfiles.rs:89`) |
| `RERANK_DEPTH` (*bench*) | 16. Subirlo exige subir también `LEG_K`: dos piernas de 24 dan como mucho 48 candidatos, y el reranker procesa más documentos por búsqueda |
| Calidad del verificador (*bench*) | Sin muestra validada por el historiador |
| ¿Seis roles son demasiados? ¿Cuánta latencia agregan en serie? (*bench*) | Sin medir |
| ¿La prospección debe ser un agente aparte? | Hoy registra un aviso de cobertura y el trabajo sigue (`coverage_warning_accepted`) |
| Replicación de `estado.sqlite` entre dispositivos | Sin código |
| Retirar el módulo `informe_secciones` (en disco) | Lo usan solo `agente.rs` y `paper.rs`; el informe por secciones del flujo de investigación ya no depende de él |

## 3. Decisiones vigentes que no están en otro lado

**Frontera con Lite/Pro.** Lite/Pro procesan las fuentes (OCR, extracción,
transcripción, NER, embeddings, chunking, tripletes) y el agente solo las lee. El agente
nunca escribe en las tablas de procesamiento: si encuentra un asset sin procesar, lo
reporta como brecha. Su estado propio vive en `estado.sqlite`, aparte del archivo.

**Fuera de alcance.**
- Procesar el corpus (lo anterior).
- VLM sobre escaneos, fine-tuning, scraping de Google Scholar o agentes de navegador
  (se usan OpenAlex, CrossRef y la API local de Zotero).
- Reemplazar el chat RAG: el agente es otra cosa.
- Concurrencia entre agentes o aislamiento de filesystem.

**WAL con la app cerrada.** Una conexión de solo lectura falla con `SQLITE_CANTOPEN`
si la app está cerrada (falta el `-shm`). No se resuelve con `immutable=1`: en
producción el agente corre dentro del proceso de Lite/Pro, con la app abierta.

**Fechas parciales.** Filtrar y ordenar van por las columnas `year`/`month`/`day` (nulas
donde falta precisión), nunca por el texto `date`, que queda en ISO reducido («1965»,
«1965-03») solo para leer: SQLite toma `1965` como día juliano y devuelve el año -4707
sin error.

**Auditar decisiones de un gate.** Aprobar sin editar también crea una versión nueva del
plan, y al resolverse el gate la fila pendiente de `human_decisions` pasa a `obsolete=1`.
`human_decisions` sola no distingue «aprobar» de «editar y aprobar»: hay que comparar el
`content_json` de las versiones del plan.

**El corpus medido (2026-08-05).** La fuente de error dominante era la cobertura, no la
precisión: 255 de ~418 ítems reales (61 %) no tenían chunks, y la colección SOIP 1965
entera era invisible. Un verificador no puede detectar documentos que nunca recuperó:
un informe podía salir `supported` en cada afirmación y ser falso por omisión. De ahí
el aviso de cobertura de la prospección y `paginas_sin_chunks`.
