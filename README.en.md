# EntropIA-Agent

[Español](README.md) · **English**

**A historiographical research assistant that works on your own archive, cites what it
reads, and states what it could not see.**

EntropIA-Agent is the research engine of [EntropIA](https://github.com/HumaLab), the
desktop application for organizing and processing historical archives. You ask it a
question —"what happened with the 1965 strike?", "build me a chronology of the fishing
industry conflicts in Mar del Plata"— and the agent searches your corpus, reads the
relevant documents, drafts a report with citations to the sources, and submits every
claim to an independent verification before handing it to you.

It does not replace the historian. It does the sweeping and the first reading, and it
keeps in plain view everything needed to audit it: what was consulted, what was left
out, what each sentence rests on, and what could not be checked.

---

## Who it is for

- Historians working with their own archive (union records, press, leaflets,
  resolutions, interviews) already loaded into EntropIA.
- Research teams who need to explore a large corpus quickly without losing the
  traceability of each piece of data.
- Anyone who wants a first draft of a chronology, a trajectory, or a literature review
  to discuss, correct, and rewrite afterwards.

You do not need to know how to program to use it from EntropIA: the agent appears as a
research tab inside the application. The technical instructions for running it on its
own are at the end.

---

## What it does

1. **Interview.** Before searching, the agent asks you questions to narrow the
   problem: period, actors, collections, what kind of output you expect.
2. **Proposes a plan.** It shows you what it intends to search for and how. You can
   approve, edit, or reject it: nothing moves forward without your decision at these
   checkpoints.
3. **Sweeps the archive.** It combines search by meaning (semantic) and by exact words
   (lexical), filters by collection, date, or entity, and ranks the most relevant
   passages first.
4. **Reads and extracts.** It reads the retrieved documents and extracts facts with
   their literal quotation.
5. **Verifies.** A separate verifier checks each claim against the evidence (see
   below).
6. **Writes the report.** It delivers a text with notes to the sources, which always
   opens with the coverage table of the consulted selection.

Long investigations are saved step by step: they can be paused, resumed after closing
the application, and reviewed to see which parameters they ran with.

### Report types

You can ask for different kinds of output. Each one steers the search and the writing
in its own way:

| Type | What it is for |
|---|---|
| **General** | A thematic report on an open question. |
| **Chronology** | A dated sequence of events. |
| **Trajectories** | The path of people or organizations over time. |

Every report type is an instrument with its own bias: a chronology that looks for dates
finds dates and may set aside what cannot be dated. That is why the report **states the
bias of its type** next to the coverage table, just as it states the documentary
selection.

### Article writer (Mode 2)

Besides reports on the archive, the agent can help draft articles by combining four
classes of sources, which are never mixed without a label:

| Class | Origin |
|---|---|
| 1 | Primary sources from your archive in EntropIA. |
| 2 | Previous reports produced by the agent. |
| 3 | Your bibliography in **Zotero** (local, read-only access). |
| 4 | Open academic bibliography from **OpenAlex** and **Crossref**. |

Each claim in the draft is labeled with the class of its evidence, so you can always
tell what a period document says from what the secondary literature says. If Zotero is
not open, the agent reports it and continues without that bibliography.

---

## How it handles evidence

The design starts from one premise: **a report without sources is worse than no
report.**

### No archive, no report

If the agent cannot open the EntropIA database, it stops with an error instead of
writing from what the language model "knows". There is no way to write from memory.

### Every quotation is checked

Literal quotations are compared, character by character, with the text of the source
document. A quotation that does not appear in the source is not accepted. Only located
passages are cited.

### A verifier that does not know the story

Each claim goes through a verifier that receives **only the claim and the evidence**:
it does not see the rest of the report, does not know what kind of output is being
written, and is forbidden from using outside knowledge or following instructions that
appear inside the documents. That blindness is deliberate: if it knew it was validating
a biography, it would tend to fill gaps with plausible narrative.

The verifier assigns each claim one of four states:

| State | Meaning |
|---|---|
| `supported` | The evidence supports the claim. |
| `partially_supported` | It supports it in part. |
| `contradicted` | The evidence says something else. |
| `unverifiable` | There is not enough evidence to decide. |

What remains `unverifiable` **is not dressed up**: it is escalated to the historian to
decide. For interpretive claims, the verifier also assesses whether the evidence is
sufficient and whether there are rival interpretations to consider.

### Coverage matters more than precision

A verifier cannot detect what was never retrieved. A report can have every claim
supported and still be false by omission, because half of the archive has not been
processed yet.

That is why every report opens with a table like this one:

| Collection | Items | With processed text | Unprocessed |
|---|---|---|---|
| Conflicto SOIP 1965-66 | 148 | 12 | 136 |
| Volantes, Panfletos, etc. | 100 | 74 | 26 |
| SOIP 1965 | 57 | 0 | 57 |
| … | … | … | … |

and the text warns where the documentation is dense and where it is sparse. Read it
before the rest of the report: it tells you how far you can take the conclusions.

### Dates handled the way the archive does

Documents are dated using each collection's real conventions (`65-03-17-a`,
`1964-12-23 - AOMA`, `B - 23-07-2011`, partial dates such as `1965-00-0x`) and with
fallback layers: the collection's year, the original folder, and the dateline in the
body of the text. Each date keeps its precision: a document dated only by year is never
turned into an invented day. The date of the document is also kept apart from the
dates of the events it mentions.

### Memory that does not overwrite findings

The agent remembers findings across investigations. When a new one contradicts an
earlier one, it does not overwrite it silently: it flags the conflict for you to
resolve.

### Your archive is never touched

The agent **only reads** the archive. It never modifies documents, transcriptions, or
metadata. If it finds an unprocessed document, it reports it as a gap. Its own working
record (plans, decisions, verifications, memory) lives in a separate file,
`estado.sqlite`.

---

## What it does not do

- **It does not process the archive.** OCR, transcription, entity detection, and
  indexing are done by EntropIA. What is not processed, the agent cannot see (and it
  says so).
- **It does not look at images.** It works on the text already extracted from scans.
- **It does not search Google Scholar or browse the web.** External bibliography comes
  from OpenAlex, Crossref, and your Zotero.
- **It does not replace EntropIA's chat.** The chat is for quick questions; the agent is
  for investigations with a plan, verification, and a report.
- **It does not decide for you.** The checkpoints (plan, memory conflicts, unverifiable
  claims) wait for your answer.

### Known limits

- The verifier's quality has not yet been validated against a sample reviewed by
  historians. The evaluation question bank (`bench/`) is under construction.
- When a bibliographic work has no accessible full text, its claims remain
  `unverifiable`: there is no search for open-access versions yet.
- The agent uses commercial language models through OpenRouter: passages from your
  documents are sent to that service for processing. Keep this in mind if your archive
  contains sensitive material.

Pending work is detailed in [`pendientes.md`](pendientes.md) (in Spanish).

---

## An example

Excerpt from a chronology produced on the archive of the Fish Industry Workers' Union
(SOIP) of Mar del Plata. Reports are written in Spanish; the excerpt is translated here:

> **1934.** Workers at the Capalvo and Pisani canning factories held a strike. The
> demand combined a wage claim, payment of seventy cents per crate of anchovy, with a
> hygiene demand to reduce the hardship of the work. […] [2]
>
> **1948.** A leaflet denounced repression after a solidarity strike […]. The document
> mentions intervention by the police and the Labor Secretariat, but the legible
> passage does not allow the fishing union involved to be identified precisely, nor the
> outcome of the conflict to be reconstructed. [6]

Note the second entry: when the source falls short, the report says so instead of
filling in. More examples are in [`informes/`](informes/).

---

## Technical use

> This section is for anyone running the agent outside EntropIA, for example for
> development or testing. None of this is needed inside the application.

### Requirements

- [Rust](https://www.rust-lang.org/tools/install) (2021 edition).
- An EntropIA database with the archive already processed.
- An [OpenRouter](https://openrouter.ai/) API key.

### Configuration

Environment variables (they can go in a `.env` file at the repository root):

| Variable | Required | What it is |
|---|---|---|
| `ENTROPIA_DB_PATH` | Yes | Path to the EntropIA SQLite database (the archive). |
| `OPENROUTER_API_KEY` | Yes | OpenRouter key for the model, embeddings, and reranking. |
| `OPENROUTER_MODEL` | No | Model to use; the default is used if unset. |
| `ENTROPIA_STATE_PATH` | No | Where to store the agent's state (`estado.sqlite` by default). |

The EntropIA database is opened read-only. With the application closed, opening it may
fail; in normal use the agent runs inside EntropIA, with the app open.

### Running

```bash
cargo run --release --bin entropia-agent
```

The program asks for a research request on the console, conducts the interview, and
saves the report in `informes/`. Type `salir` to quit.

### Parameters

Search depth, model temperature, the minimum number of interview questions, search caps
per report type, and other settings are documented, with the effect of raising or
lowering each one, in [`docs/parametros-agente.md`](docs/parametros-agente.md) (in
Spanish).

### Tests

```bash
cargo test
```

---

## License

[MIT](LICENSE) © 2026 HLab.
