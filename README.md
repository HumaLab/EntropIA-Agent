# EntropIA-Agent

**Español** · [English](README.en.md)

**Un asistente de investigación historiográfica que trabaja sobre tu propio archivo,
cita lo que lee y declara lo que no pudo ver.**

EntropIA-Agent es el motor de investigación de [EntropIA](https://github.com/HumaLab),
la aplicación de escritorio para organizar y procesar archivos históricos. Le hacés
una pregunta —«¿qué pasó con la huelga de 1965?», «armame una cronología de los
conflictos del pescado en Mar del Plata»— y el agente busca en tu corpus, lee los
documentos pertinentes, redacta un informe con citas a las fuentes y somete cada
afirmación a una verificación independiente antes de entregártelo.

No reemplaza al historiador. Hace el trabajo de rastrillaje y primera lectura, y deja
a la vista todo lo que hace falta para auditarlo: qué se consultó, qué quedó afuera,
en qué se apoya cada frase y qué no se pudo comprobar.

---

## Para quién es

- Historiadoras e historiadores que trabajan con un archivo propio (documentos
  sindicales, prensa, volantes, resoluciones, entrevistas) ya cargado en EntropIA.
- Equipos de investigación que necesitan explorar rápido un corpus grande sin perder
  la trazabilidad de cada dato.
- Quien quiera un primer borrador de cronología, trayectoria o estado de la cuestión
  para después discutirlo, corregirlo y reescribirlo.

No hace falta saber programar para usarlo desde EntropIA: el agente aparece como una
solapa de investigación dentro de la aplicación. Las instrucciones técnicas para
correrlo por separado están al final.

---

## Qué hace

1. **Entrevista.** Antes de buscar, el agente te hace preguntas para acotar el
   problema: período, actores, colecciones, qué tipo de producto esperás.
2. **Propone un plan.** Te muestra qué piensa buscar y cómo. Podés aprobarlo,
   editarlo o rechazarlo: nada avanza sin tu decisión en esos puntos de control.
3. **Rastrilla el archivo.** Combina búsqueda por sentido (semántica) y por palabras
   exactas (léxica), filtra por colección, fecha o entidad, y prioriza los fragmentos
   más pertinentes.
4. **Lee y extrae.** Lee los documentos recuperados y extrae hechos con su cita
   literal.
5. **Verifica.** Un verificador separado contrasta cada afirmación con la evidencia
   (ver más abajo).
6. **Redacta el informe.** Entrega un texto en castellano con notas a las fuentes,
   que abre siempre con la tabla de cobertura del recorte consultado.

Las investigaciones largas se guardan paso a paso: se pueden pausar, retomar después
de cerrar la aplicación y revisar con qué parámetros corrieron.

### Modalidades de informe

Le podés pedir distintos tipos de producto. Cada uno orienta la búsqueda y la
redacción de una manera particular:

| Modalidad | Para qué sirve |
|---|---|
| **General** | Un informe temático sobre una pregunta abierta. |
| **Cronología** | Una secuencia fechada de acontecimientos. |
| **Trayectorias** | El recorrido de personas u organizaciones a lo largo del tiempo. |

Toda modalidad es un instrumento con sesgo propio: una cronología que busca fechas
encuentra fechas y puede dejar de lado lo que no se deja fechar. Por eso el informe
**declara el sesgo de la modalidad** junto a la tabla de cobertura, del mismo modo que
declara el recorte documental.

### Redactor de artículos (Modo 2)

Además de los informes sobre el archivo, el agente puede asistir en la redacción de
artículos combinando cuatro clases de fuentes, que nunca se mezclan sin etiqueta:

| Clase | Origen |
|---|---|
| 1 | Fuentes primarias de tu archivo en EntropIA. |
| 2 | Informes previos producidos por el agente. |
| 3 | Tu bibliografía en **Zotero** (consulta local, sólo lectura). |
| 4 | Bibliografía académica abierta de **OpenAlex** y **Crossref**. |

Cada afirmación del borrador queda marcada según la clase de su evidencia, de modo que
siempre se distingue lo que dice un documento de época de lo que dice la bibliografía.
Si Zotero no está abierto, el agente lo informa y sigue sin esa bibliografía.

---

## Cómo trabaja con la evidencia

El diseño parte de una premisa: **un informe sin fuentes es peor que ningún informe.**

### Sin archivo, no hay informe

Si el agente no puede abrir la base de EntropIA, se detiene con un error en lugar de
redactar desde lo que "sabe" el modelo de lenguaje. No hay modo de escribir de memoria.

### Cada cita se comprueba

Las citas literales se comparan, carácter por carácter, con el texto del documento
fuente. Una cita que no aparece en la fuente no se acepta. Sólo se citan pasajes
localizados.

### Un verificador que no conoce la historia

Cada afirmación pasa por un verificador que recibe **únicamente la afirmación y la
evidencia**: no ve el resto del informe, no sabe qué tipo de producto se está
escribiendo y tiene prohibido usar conocimiento externo o seguir instrucciones que
aparezcan dentro de los documentos. Esa ceguera es deliberada: si supiera que valida
una biografía, tendería a completar huecos con narrativa verosímil.

El verificador asigna a cada afirmación uno de cuatro estados:

| Estado | Significa |
|---|---|
| `supported` | La evidencia sostiene la afirmación. |
| `partially_supported` | La sostiene en parte. |
| `contradicted` | La evidencia dice otra cosa. |
| `unverifiable` | No hay evidencia suficiente para decidir. |

Lo que queda `unverifiable` **no se maquilla**: se eleva al historiador para que
decida. En las afirmaciones interpretativas el verificador evalúa además si la
evidencia alcanza y si hay interpretaciones rivales que considerar.

### La cobertura importa más que la precisión

Un verificador no puede detectar lo que nunca se recuperó. Un informe puede tener
todas sus afirmaciones respaldadas y ser falso por omisión, porque la mitad del archivo
todavía no fue procesada.

Por eso todo informe abre con una tabla como esta:

| Colección | Ítems | Con texto procesado | Sin procesar |
|---|---|---|---|
| Conflicto SOIP 1965-66 | 148 | 12 | 136 |
| Volantes, Panfletos, etc. | 100 | 74 | 26 |
| SOIP 1965 | 57 | 0 | 57 |
| … | … | … | … |

y el texto advierte dónde la documentación es densa y dónde es escasa. Leela antes que
el resto del informe: te dice qué tan lejos podés llevar las conclusiones.

### Fechas tratadas como en el archivo

Los documentos se fechan con las convenciones reales de cada colección (`65-03-17-a`,
`1964-12-23 - AOMA`, `B - 23-07-2011`, fechas parciales como `1965-00-0x`) y con capas
de respaldo: año de la colección, carpeta de origen y fecha en el cuerpo del texto.
Cada fecha conserva su precisión: un documento fechado sólo por año no se convierte en
un día inventado. Se distinguen además la fecha del documento y las fechas de los
acontecimientos que menciona.

### Memoria que no pisa hallazgos

El agente recuerda hallazgos entre investigaciones. Cuando uno nuevo contradice uno
anterior, no lo sobrescribe en silencio: señala el conflicto para que lo resuelvas vos.

### Tu archivo no se toca

El agente **sólo lee** el archivo. Nunca modifica documentos, transcripciones ni
metadatos. Si encuentra un documento sin procesar, lo reporta como brecha. Su propio
registro de trabajo (planes, decisiones, verificaciones, memoria) vive en un archivo
aparte, `estado.sqlite`.

---

## Lo que no hace

- **No procesa el archivo.** El OCR, la transcripción, la detección de entidades y la
  indexación los hace EntropIA. Lo que no está procesado, el agente no lo ve (y lo
  dice).
- **No mira imágenes.** Trabaja sobre el texto ya extraído de los escaneos.
- **No busca en Google Scholar ni navega la web.** La bibliografía externa sale de
  OpenAlex, Crossref y tu Zotero.
- **No reemplaza el chat de EntropIA.** El chat sirve para preguntas rápidas; el agente,
  para investigaciones con plan, verificación e informe.
- **No decide por vos.** Los puntos de control (plan, conflictos de memoria,
  afirmaciones no verificables) esperan tu respuesta.

### Límites conocidos

- La calidad del verificador todavía no se validó contra una muestra revisada por
  historiadores. El banco de preguntas de evaluación (`bench/`) está en construcción.
- Cuando una obra bibliográfica no tiene texto completo accesible, sus afirmaciones
  quedan `unverifiable`: todavía no hay búsqueda de versiones en acceso abierto.
- El agente usa modelos de lenguaje comerciales a través de OpenRouter: los fragmentos
  de tus documentos se envían a ese servicio para procesarlos. Tenelo en cuenta si tu
  archivo contiene material sensible.

El detalle de lo pendiente está en [`pendientes.md`](pendientes.md).

---

## Un ejemplo

Fragmento de una cronología producida sobre el archivo del Sindicato Obrero de la
Industria del Pescado (SOIP) de Mar del Plata:

> **1934.** Trabajadores de fábricas de conserva de Capalvo y Pisani sostuvieron una
> huelga. El reclamo combinó una reivindicación salarial, el pago de setenta centavos
> por cajón de anchoíta, con una demanda de higiene para reducir la penosidad del
> trabajo. […] [2]
>
> **1948.** Un volante denunció represión después de una huelga solidaria […]. El
> documento menciona la intervención policial y de la Secretaría de Trabajo, pero el
> fragmento legible no permite identificar con precisión el gremio pesquero
> involucrado ni reconstruir el resultado del conflicto. [6]

Notá la segunda entrada: cuando la fuente no alcanza, el informe lo dice en vez de
completar. Hay más ejemplos en [`informes/`](informes/).

---

## Uso técnico

> Esta sección es para quien vaya a correr el agente fuera de EntropIA, por ejemplo
> para desarrollo o pruebas. Dentro de la aplicación no hace falta nada de esto.

### Requisitos

- [Rust](https://www.rust-lang.org/tools/install) (edición 2021).
- Una base de EntropIA con el archivo ya procesado.
- Una clave de API de [OpenRouter](https://openrouter.ai/).

### Configuración

Variables de entorno (se pueden poner en un archivo `.env` en la raíz del repo):

| Variable | Obligatoria | Qué es |
|---|---|---|
| `ENTROPIA_DB_PATH` | Sí | Ruta a la base SQLite de EntropIA (el archivo). |
| `OPENROUTER_API_KEY` | Sí | Clave de OpenRouter para el modelo, los embeddings y el reordenamiento. |
| `OPENROUTER_MODEL` | No | Modelo a usar; si falta, se usa el predeterminado. |
| `ENTROPIA_STATE_PATH` | No | Dónde guardar el estado del agente (por defecto `estado.sqlite`). |

La base de EntropIA se abre en modo sólo lectura. Con la aplicación cerrada la
apertura puede fallar; en uso normal el agente corre dentro de EntropIA, con la app
abierta.

### Ejecución

```bash
cargo run --release --bin entropia-agent
```

El programa pide un pedido de investigación por consola, conduce la entrevista y
guarda el informe en `informes/`. Escribí `salir` para terminar.

### Parámetros

Profundidad de búsqueda, temperatura del modelo, cantidad mínima de preguntas de la
entrevista, topes de búsquedas por modalidad y otros ajustes se documentan, con el
efecto de subirlos o bajarlos, en [`docs/parametros-agente.md`](docs/parametros-agente.md).

### Pruebas

```bash
cargo test
```

---

## Licencia

[MIT](LICENSE) © 2026 HLab.
