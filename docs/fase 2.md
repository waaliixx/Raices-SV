# Fase 2: Estado del Arte y Fundamentación Científica

**Proyecto:** Raíces SV — Plataforma de reservas y experiencias para micronegocios de ecoturismo local
**Asignatura:** Bases de Datos II — Universidad de El Salvador, Facultad Multidisciplinaria de Occidente
**Arquitectura documentada (implementación vigente):** aplicación web progresiva (PWA) desarrollada con TypeScript y Vite · almacenamiento local en IndexedDB · cola de solicitudes pendientes enviadas por HTTP con claves de idempotencia · API REST en Rust con Axum · Apache CouchDB como base de datos documental

> **Nota de alcance.** Este documento no repite la Fase 1 ni la modifica. Se limita a situar el proyecto dentro de la literatura existente y a fundamentar las tecnologías y mecanismos que el sistema utiliza actualmente. No se reportan resultados experimentales propios: las metas de la sección 4.3 de la Fase 1 siguen siendo metas iniciales por validar.
>
> **Coherencia con la Fase 1.** La Fase 1 describe, a nivel de propuesta, un cliente «TypeScript/Node.js» (con alternativa Dart/Flutter) y una sincronización basada en el Couch Replication Protocol. En el sistema vigente, el cliente es una PWA que se ejecuta en el navegador (Node.js se emplea solo como herramienta de desarrollo y compilación junto con Vite), los datos pendientes se conservan en IndexedDB y se envían al backend mediante una cola de solicitudes HTTP con idempotencia; el backend en Rust (Axum) es el único componente que se comunica con CouchDB. Esta fase documenta esa implementación. El protocolo de replicación de CouchDB se conserva únicamente como marco conceptual y como alternativa no adoptada para la sincronización cliente–servidor.

---

## 2.1. Estrategia de búsqueda bibliográfica

### 2.1.1. Alcance y estado de la búsqueda

El procedimiento descrito en esta sección es un **protocolo de búsqueda propuesto** para localizar y ampliar los antecedentes del proyecto. **No se afirma que se haya ejecutado una revisión sistemática ni una búsqueda avanzada completa en las bases de datos indicadas.** Las fuentes incluidas en este documento provienen de una selección dirigida de literatura arbitrada y de documentación técnica oficial de las tecnologías empleadas; su pertinencia se justifica en la matriz de la sección 2.2. Las cifras de resultados de cada consulta no se incluyen porque no existe una bitácora de ejecución.

### 2.1.2. Ejes conceptuales

La búsqueda se organiza en cinco ejes derivados de la pregunta técnica de la Fase 1 y de la arquitectura vigente:

| Eje | Concepto central | Relación con el proyecto |
|---|---|---|
| E1 | Bases de datos NoSQL documentales, versionado y concurrencia | Justifica el uso de Apache CouchDB |
| E2 | Rendimiento, eficiencia y seguridad de lenguajes compilados (Rust) y de servicios web asíncronos | Justifica la API en Rust con Axum |
| E3 | Aplicaciones web progresivas, almacenamiento local y arquitecturas offline-first / local-first | Justifica la PWA con TypeScript/Vite y la persistencia en IndexedDB |
| E4 | Procesamiento de solicitudes pendientes, idempotencia y control de concurrencia optimista | Sustenta el envío diferido de operaciones y la prevención de reservas duplicadas |
| E5 | Consistencia eventual, replicación y resolución de conflictos | Marco conceptual de CouchDB y de las alternativas no adoptadas (replicación, CRDT) |

Se emplea una estrategia por bloques: cada eje se expresa como un conjunto de sinónimos unidos por `OR`, y los bloques se combinan con `AND`. Los términos se formulan en inglés por ser el idioma predominante de las bases consultadas; los términos en español se reservan para búsquedas complementarias de contexto local.

### 2.1.3. Bloques de términos

| Bloque | Términos (unidos con OR) |
|---|---|
| B1 – Base de datos | `"Apache CouchDB"` OR `CouchDB` OR `"document-oriented database"` OR `"NoSQL database"` OR `"document store"` |
| B2 – Backend | `Rust` OR `"Rust backend"` OR `Axum` OR `Tokio` OR `"asynchronous I/O"` OR `"memory safety"` OR `"web server"` |
| B3 – Cliente | `"progressive web app"` OR `PWA` OR `IndexedDB` OR `"service worker"` OR `"web storage"` OR `TypeScript` |
| B4 – Offline, reintentos y concurrencia | `"offline-first"` OR `"local-first"` OR `idempotence` OR `idempotency` OR `"request retry"` OR `"optimistic concurrency control"` OR `"multiversion concurrency control"` |
| B5 – Consistencia | `"eventual consistency"` OR `"data replication"` OR `"conflict resolution"` OR `CRDT` OR `"revision tree"` |
| B6 – Contexto | `"intermittent connectivity"` OR `"unreliable network"` OR `"low bandwidth"` OR `rural` OR `"small business"` OR `tourism` |

### 2.1.4. Cadenas booleanas

**Cadena principal (C1).** Combina los ejes de la arquitectura vigente:

```text
("Apache CouchDB" OR CouchDB OR "document-oriented database" OR "NoSQL database")
AND ("progressive web app" OR PWA OR IndexedDB OR "service worker" OR "offline-first" OR "local-first")
AND (idempotence OR idempotency OR "optimistic concurrency control" OR "request retry")
AND (Rust OR Axum OR "memory safety" OR "web server")
```

Dado que la intersección de cuatro bloques puede arrojar muy pocos resultados, la cadena principal se complementa con cadenas por eje y por pares:

| Código | Propósito | Cadena |
|---|---|---|
| C2 | E1 + E5: CouchDB, versionado y consistencia | `(CouchDB OR "document-oriented database") AND ("eventual consistency" OR "multiversion concurrency control" OR "conflict resolution")` |
| C3 | E2: Rust y servicios web | `(Rust OR "Rust programming language") AND (performance OR "memory safety" OR "energy efficiency" OR concurrency OR "web server")` |
| C4 | E3: PWA y almacenamiento local | `("progressive web app" OR PWA) AND (IndexedDB OR "service worker" OR "offline-first" OR "local-first")` |
| C5 | E4: idempotencia y reintentos | `(idempotence OR idempotency) AND ("retry" OR "distributed systems" OR "web API" OR "REST")` |
| C6 | E4: concurrencia optimista | `("optimistic concurrency control" OR "optimistic concurrency") AND (database OR "document store" OR "web application")` |
| C7 | Brecha: Rust + base de datos documental | `Rust AND (CouchDB OR "document database" OR NoSQL) AND (benchmark OR "performance evaluation" OR "resource consumption")` |
| C8 | Contexto de aplicación | `("offline-first" OR "intermittent connectivity") AND ("small business" OR tourism OR rural OR "developing countries")` |

#### Adaptación de la sintaxis por repositorio

Cada plataforma tiene su propia sintaxis y límites de operadores, por lo que las cadenas deben reescribirse y registrarse tal como se ejecuten:

| Repositorio | Campos de búsqueda sugeridos | Observaciones |
|---|---|---|
| **IEEE Xplore** | Búsqueda de comando: `("All Metadata":"CouchDB" OR "All Metadata":"NoSQL") AND ...`, o búsqueda avanzada por título, resumen y palabras clave | Filtrar por rango de años y tipo de contenido (conferencias, revistas) |
| **ACM Digital Library** | `[Abstract: ...] AND [Title: ...]`; búsqueda avanzada | Útil para trabajos de sistemas, bases de datos y lenguajes (SIGMOD, PLDI, POPL, Onward!) |
| **ScienceDirect** | Campos *Title, abstract or author-specified keywords* | Limita el número de operadores booleanos por campo; conviene dividir las cadenas largas en varias consultas |
| **Scopus** | `TITLE-ABS-KEY( ... ) AND PUBYEAR > 2014` | Permite combinar bloques por campo y exportar la metadata para depuración de duplicados |

> Los resultados de cada consulta (número de registros, fecha de ejecución y filtros aplicados) deberán registrarse en una bitácora de búsqueda. Este documento no incluye esas cifras porque la búsqueda en las cuatro bases aún debe ejecutarse y documentarse por el equipo.

### 2.1.5. Delimitación temática y temporal

- **Temática:** bases de datos documentales y NoSQL; versionado, concurrencia optimista y consistencia eventual; PWA, almacenamiento local y arquitecturas offline-first/local-first; idempotencia y reintentos en sistemas distribuidos; rendimiento, uso de recursos y seguridad de Rust en servicios de backend; sistemas de reservas o gestión para pequeñas empresas con conectividad limitada.
- **Temporal:** publicaciones de **2015 a 2026**, ya que Rust alcanzó su primera versión estable en 2015 y el desarrollo de aplicaciones web progresivas se consolidó después. Se admiten como **excepción las obras fundacionales** (por ejemplo, sobre control de concurrencia optimista, consistencia eventual o el estilo arquitectónico REST), debidamente justificadas.
- **Idioma:** inglés y español.
- **Tipo de fuente:** artículos de revistas y conferencias arbitradas como fuente principal; estándares y documentación técnica oficial (Apache CouchDB, W3C, IETF, MDN, Axum, Tokio, Vite) como fuente complementaria para describir el comportamiento de las tecnologías.

### 2.1.6. Criterios de inclusión y exclusión

| Criterios de inclusión | Criterios de exclusión |
|---|---|
| **CI1.** Publicación arbitrada (revista o conferencia), estándar o documentación técnica oficial. | **CE1.** Entradas de blog, foros o comparativas sin metodología verificable (incluidas las de plataformas como DEV Community o Medium). |
| **CI2.** Aborda al menos uno de los ejes E1–E5. | **CE2.** Textos que mencionan las tecnologías de forma tangencial, sin análisis. |
| **CI3.** Describe un método, un modelo formal, una especificación o un experimento reproducible. | **CE3.** Publicaciones duplicadas o versiones previas de un trabajo ya incluido. |
| **CI4.** Está en el rango temporal definido o es una obra fundacional justificada. | **CE4.** Documentos sin acceso al texto completo o sin identificadores verificables (DOI, ISBN, URL estable). |
| **CI5.** Está en inglés o español. | **CE5.** Trabajos centrados exclusivamente en tecnologías ajenas a la arquitectura vigente, sin aporte conceptual transferible. |

**Procedimiento de selección propuesto:** (1) ejecutar las cadenas en los cuatro repositorios; (2) eliminar duplicados; (3) cribado por título y resumen; (4) lectura completa de los candidatos; (5) verificación de que cada afirmación del documento esté respaldada por la fuente citada; (6) registro del flujo de selección.

> **Observación sobre la literatura de Rust.** Las comparaciones de rendimiento de servidores web en Rust frente a otros lenguajes suelen difundirse en entradas de blog; de encontrarse sin método reproducible, deberán excluirse por CE1. Por ello, en la matriz se incorporan estudios arbitrados sobre eficiencia energética, seguridad de memoria y corrección formal de Rust, y la documentación oficial de Axum y Tokio solo para describir el diseño de estas tecnologías, no para sustentar afirmaciones de rendimiento.

---

## 2.2. Matriz de estudios antecedentes

> **Criterio de lectura.** La columna de resultados resume únicamente lo que cada fuente declara. La columna de relación con el proyecto indica la utilidad del estudio para nuestra investigación, sin atribuirle hallazgos que la fuente no contiene.

### 2.2.1. Bases de datos NoSQL distribuidas y consistencia

| Autor y año | Título | Objetivo | Metodología | Tecnologías | Resultados principales | Limitaciones | Relación con nuestro proyecto |
|---|---|---|---|---|---|---|---|
| Cattell (2011) | *Scalable SQL and NoSQL data stores* | Examinar las características de almacenes de datos SQL y NoSQL escalables | Revisión comparativa de más de veinte sistemas, clasificados por modelo de datos y por características como replicación y consistencia | Almacenes clave-valor, documentales, de registros extensibles y SQL escalables | Describe los modelos de datos y los compromisos de diseño (replicación, consistencia, concurrencia) entre sistemas | Es un estudio descriptivo, sin pruebas de rendimiento propias; los sistemas analizados han evolucionado desde su publicación | Ofrece el marco conceptual para ubicar a CouchDB como almacén documental |
| DeCandia et al. (2007) | *Dynamo: Amazon's highly available key-value store* | Diseñar un almacén altamente disponible para los servicios de Amazon | Diseño e implementación del sistema, con experiencia operativa en producción | Dynamo; hashing consistente, relojes vectoriales, consistencia eventual | Muestra que es viable sacrificar consistencia fuerte para ganar disponibilidad en un sistema replicado de gran escala | Sistema propietario de clave-valor; no es documental ni contempla clientes con almacenamiento local; el contexto es de centros de datos | Antecedente de la consistencia eventual y de la detección de versiones concurrentes, conceptos presentes en el modelo de CouchDB |
| Abadi (2012) | *Consistency tradeoffs in modern distributed database system design: CAP is only part of the story* | Plantear que el compromiso entre consistencia y latencia existe aun sin particiones de red | Análisis conceptual; propone el modelo PACELC | Sistemas distribuidos replicados (análisis conceptual) | Distingue el compromiso ante particiones (disponibilidad frente a consistencia) del compromiso en operación normal (latencia frente a consistencia) | Propuesta teórica sin evaluación experimental | Sirve para interpretar la latencia y la consistencia que se medirán en las pruebas bajo red degradada |
| Vogels (2009) | *Eventually consistent* | Explicar los modelos de consistencia en sistemas distribuidos a gran escala y sus implicaciones para el desarrollador | Artículo de práctica basado en la experiencia con sistemas de gran escala | Sistemas distribuidos replicados; modelos de consistencia | Describe la consistencia eventual y sus variantes, y justifica por qué los sistemas la adoptan para mantener disponibilidad | No incluye evaluación experimental propia; el contexto es de servicios a gran escala | Aporta definiciones para describir el comportamiento de CouchDB y la visibilidad de las escrituras en el sistema |

### 2.2.2. Backend con lenguajes compilados (Rust)

| Autor y año | Título | Objetivo | Metodología | Tecnologías | Resultados principales | Limitaciones | Relación con nuestro proyecto |
|---|---|---|---|---|---|---|---|
| Pereira et al. (2017) | *Energy efficiency across programming languages: How do energy, time, and memory relate?* | Comparar el consumo de energía, el tiempo de ejecución y el uso de memoria entre lenguajes | Medición experimental con problemas del Computer Language Benchmarks Game en 27 lenguajes | Lenguajes compilados, interpretados y de máquina virtual, entre ellos Rust | Los lenguajes compilados tienden a ser más eficientes en energía y tiempo; Rust figura entre los más eficientes del conjunto estudiado | Usa programas de referencia de cómputo; no mide servidores web ni acceso a bases de datos | Respalda de forma general la expectativa de eficiencia de Rust, pero no la demuestra para una API REST que delega el almacenamiento a CouchDB |
| Qin et al. (2020) | *Understanding memory and thread safety practices and issues in real-world Rust programs* | Caracterizar el uso de código `unsafe` y los errores de memoria y concurrencia en Rust | Estudio empírico de proyectos reales de Rust y de errores publicados en ellos | Rust, `unsafe`, mecanismos de propiedad y préstamos | Documenta cómo se usa `unsafe` y qué clases de errores de memoria y de concurrencia siguen apareciendo en programas reales | Se centra en la corrección y no en el rendimiento; la muestra se limita a ciertos proyectos | Matiza la justificación de la Fase 1: la seguridad de Rust reduce, pero no elimina, los errores de concurrencia |
| Jung et al. (2018) | *RustBelt: Securing the foundations of the Rust programming language* | Demostrar formalmente la solidez del sistema de tipos de Rust | Modelo formal (λRust) con demostración mecanizada en Coq, incluyendo bibliotecas que usan `unsafe` | Rust, lógica de separación, Coq | Prueba la seguridad de un subconjunto representativo del lenguaje y de varias abstracciones de su biblioteca estándar | Cubre un subconjunto del lenguaje; no evalúa rendimiento | Fundamenta teóricamente la garantía de seguridad de memoria invocada en la Fase 1 |

### 2.2.3. Aplicaciones web progresivas y arquitecturas offline-first

| Autor y año | Título | Objetivo | Metodología | Tecnologías | Resultados principales | Limitaciones | Relación con nuestro proyecto |
|---|---|---|---|---|---|---|---|
| Biørn-Hansen et al. (2017) | *Progressive web apps: The possible web-native unifier for mobile development* | Examinar las PWA como tecnología que podría unificar las aplicaciones web y las nativas | Presentación de las características de las PWA y comparación de rendimiento mediante dos aplicaciones multiplataforma y una PWA desarrolladas para el estudio | PWA, service workers, desarrollo multiplataforma, web móvil | Plantea a las PWA como posible tecnología unificadora y analiza su rendimiento frente a enfoques multiplataforma | Se centra en el desarrollo móvil multiplataforma, no en escenarios de conectividad intermitente ni en sistemas de reservas; el estudio es de 2017 y la tecnología ha evolucionado | Respalda la elección de una PWA como forma de ofrecer un cliente único para dispositivos móviles y de escritorio |
| Majchrzak et al. (2018) | *Progressive web apps: The definite approach to cross-platform development?* | Analizar los fundamentos de las PWA en el desarrollo multiplataforma y su estado de la técnica | Análisis conceptual y revisión de las posibilidades tecnológicas de las PWA | PWA, desarrollo multiplataforma, aplicaciones web | Sostiene que las PWA pueden ser un paso hacia un enfoque unificado de desarrollo, sin presentarlas como solución definitiva | Es un análisis conceptual del desarrollo multiplataforma; no evalúa persistencia local ni sincronización | Complementa el respaldo a la PWA y recuerda que sus capacidades dependen de la plataforma y del navegador |
| Kleppmann et al. (2019) | *Local-first software: You own your data, in spite of the cloud* | Proponer ideales de diseño para aplicaciones que conservan los datos en el dispositivo del usuario y colaboran | Ensayo de diseño; contrasta enfoques existentes con siete ideales y presenta prototipos | CRDT, almacenamiento local, sincronización entre dispositivos | Muestra que ninguna de las tecnologías analizadas cumple simultáneamente todos los ideales y expone los retos pendientes | Trabajo conceptual, sin evaluación cuantitativa del rendimiento | Es el principal referente teórico del enfoque offline-first/local-first: conservar los datos en el dispositivo y sincronizar después |

### 2.2.4. Idempotencia, reintentos y control de concurrencia

| Autor y año | Título | Objetivo | Metodología | Tecnologías | Resultados principales | Limitaciones | Relación con nuestro proyecto |
|---|---|---|---|---|---|---|---|
| Helland (2012) | *Idempotence is not a medical condition* | Explicar por qué los mensajes pueden reintentarse y cómo diseñar sistemas que toleren la repetición | Artículo de práctica; análisis de la mensajería entre servicios y de la ambigüedad cuando no se recibe confirmación | Mensajería entre servicios, identificadores de operación, idempotencia | Sostiene que, como los mensajes pueden perderse o repetirse, el receptor debe poder procesar duplicados sin repetir sus efectos | Es un texto conceptual orientado a servicios a gran escala; no mide el efecto en aplicaciones web móviles | Fundamenta que un reintento tras una respuesta perdida no debe generar una segunda reserva |
| Kung y Robinson (1981) | *On optimistic methods for concurrency control* | Proponer métodos de control de concurrencia que no recurren a bloqueos | Diseño y análisis de métodos con fases de lectura, validación y escritura | Control de concurrencia optimista en bases de datos | Presenta el enfoque optimista, útil cuando se espera que los conflictos sean poco frecuentes, y lo contrasta con el bloqueo | Obra fundacional anterior a las arquitecturas web y documentales; no considera clientes con almacenamiento local | Marco teórico del control de versiones mediante revisiones que expone CouchDB |

### 2.2.5. Replicación y resolución de conflictos (alternativas no adoptadas)

Los siguientes trabajos se incluyen como contraste: describen mecanismos de sincronización automática de réplicas que el sistema vigente **no** utiliza entre el navegador y el servidor. Permiten explicar por qué se optó por una cola de solicitudes con idempotencia y un árbitro centralizado en el backend.

| Autor y año | Título | Objetivo | Metodología | Tecnologías | Resultados principales | Limitaciones | Relación con nuestro proyecto |
|---|---|---|---|---|---|---|---|
| Shapiro et al. (2011) | *Conflict-free replicated data types* | Definir tipos de datos replicados que convergen sin coordinación | Formalización de CRDT con condiciones suficientes de convergencia | CRDT basados en estado y en operaciones | Establece condiciones para garantizar la convergencia eventual sin resolución central de conflictos | Es un trabajo teórico; no describe la integración con almacenes documentales concretos | Alternativa conceptual a la resolución por un árbitro centralizado |
| Kleppmann y Beresford (2017) | *A conflict-free replicated JSON datatype* | Diseñar un tipo de dato JSON replicado capaz de fusionar ediciones concurrentes | Diseño de un algoritmo y demostración de su convergencia | CRDT, JSON | Presenta un algoritmo que fusiona automáticamente modificaciones concurrentes sobre documentos JSON | Algoritmo y prototipo; no se evalúa en un sistema de reservas ni se compara con CouchDB | Referente para el manejo de conflictos sobre JSON; su fusión automática no es adecuada por sí sola para un recurso finito como un cupo |
| Brocco et al. (2020) | *libJoTS: JSON that syncs!?* | Presentar una biblioteca para replicar de forma asíncrona y sin conexión datos JSON | Diseño de una biblioteca basada en MVCC y árboles de revisión, con pruebas de tiempo, memoria y tamaño de archivo | C/C++, JSON, MVCC; comparación con CouchDB y PouchDB | La biblioteca sincroniza datos JSON con resolución determinista de conflictos; el costo en tiempo crece linealmente con el tamaño en sus pruebas, y los autores informan un consumo de memoria elevado con archivos muy grandes | Evaluación en un solo equipo, con un flujo de edición de un documento; no es un sistema multiusuario ni usa CouchDB como base del experimento | Describe el modelo de revisiones y conflictos de CouchDB y reporta métricas de tiempo y memoria de referencia |

> La afirmación sobre la fusión automática de Kleppmann y Beresford (2017) en un recurso finito es una consideración de diseño de este proyecto, no un hallazgo de la fuente.

### 2.2.6. Fundamentos técnicos de la arquitectura vigente

Esta subsección explica, con base en estándares y documentación técnica oficial, el funcionamiento de cada tecnología y la razón de su uso. Se trata de fuentes que **describen el comportamiento de las tecnologías**; no son estudios empíricos ni sustentan afirmaciones de rendimiento.

**Aplicación web progresiva (PWA) con TypeScript y Vite.** Una PWA es una aplicación web que incorpora capacidades propias de las aplicaciones instalables, entre ellas el funcionamiento con conectividad limitada, apoyándose en tecnologías estándar de la web como los *service workers* y el manifiesto de la aplicación (Mozilla Developer Network [MDN], s. f.-a). Un *service worker* actúa como intermediario entre la aplicación, el navegador y la red, y requiere un contexto seguro (World Wide Web Consortium [W3C], s. f.-b). La literatura académica analiza a las PWA principalmente como alternativa para el desarrollo multiplataforma (Biørn-Hansen et al., 2017; Majchrzak et al., 2018). TypeScript añade tipado estático a JavaScript y se compila a código que ejecuta el navegador (Microsoft, s. f.); Vite es una herramienta de desarrollo y empaquetado para aplicaciones web (Vite, s. f.). Por ello, en este proyecto el código del cliente se ejecuta en el navegador y Node.js interviene solo como entorno de las herramientas de compilación.

**Almacenamiento local con IndexedDB.** IndexedDB es una API estándar del navegador para almacenar de forma persistente grandes cantidades de datos estructurados mediante una base de datos transaccional de objetos, con operaciones asíncronas (W3C, s. f.-a; MDN, s. f.-b). Esto permite conservar en el dispositivo las operaciones que el usuario realiza sin conexión, en línea con el principio de mantener los datos en el dispositivo y sincronizar después (Kleppmann et al., 2019). Sus límites son relevantes para el diseño: el almacenamiento está sujeto a cuotas y criterios de desalojo que dependen del navegador (MDN, s. f.-c), y IndexedDB no cifra por sí mismo el contenido que almacena.

**Cola de solicitudes pendientes e idempotencia.** Cuando una solicitud no recibe respuesta, el cliente no puede saber si el servidor la procesó o no; esta es la ambigüedad que la especificación de HTTP reconoce al permitir el reintento automático de métodos idempotentes y que no cubre al método `POST` (Fielding et al., 2022). Helland (2012) sostiene que, como los mensajes pueden repetirse, el receptor debe diseñarse para tolerar duplicados. Una práctica difundida en servicios web consiste en que el cliente envíe una clave única por operación para que el servidor reconozca los reintentos y no repita sus efectos (Stripe, s. f.). El sistema documentado aplica este enfoque de forma general: las solicitudes pendientes se envían por HTTP y se identifican mediante claves de idempotencia para evitar duplicados. **La fuente de Stripe es documentación de una práctica industrial, no evidencia académica**, y se cita solo para ilustrar el patrón.

**API REST.** REST es un estilo arquitectónico definido por restricciones como cliente-servidor, ausencia de estado entre solicitudes, interfaz uniforme y sistema en capas (Fielding, 2000). La ausencia de estado en el servidor facilita reintentar una solicitud completa cuando la conexión falla, y la interfaz uniforme permite que el cliente PWA y el backend evolucionen de forma independiente, como plantea la independencia funcional de la Fase 1 (sección 4.4).

**Control de concurrencia optimista.** Kung y Robinson (1981) describen los métodos optimistas, que permiten ejecutar operaciones sin bloquear y validan los conflictos al momento de confirmar, de modo que resultan adecuados cuando los conflictos son poco frecuentes. CouchDB aplica una forma de este enfoque: cada documento tiene un identificador (`_id`) y una revisión (`_rev`), y una modificación debe indicar la revisión vigente; si otra escritura cambió el documento, CouchDB rechaza la operación con un conflicto de versión (HTTP 409) (Apache CouchDB, s. f.-a). En consecuencia, dos escrituras concurrentes no se sobrescriben en silencio. Este documento describe la propiedad de la base de datos como fundamento teórico; **el modo concreto en que el código del backend la utiliza debe confirmarse en el repositorio** (véase la sección 2.2.8).

**Rust y Axum.** Rust garantiza seguridad de memoria y ausencia de carreras de datos en código seguro mediante su sistema de propiedad y préstamos, sin recolector de basura (Klabnik y Nichols, s. f.), con fundamentos formales (Jung et al., 2018) y limitaciones documentadas en la práctica (Qin et al., 2020). La ausencia de carreras de datos en memoria no equivale a integridad de las reservas: esta depende además de controles en la lógica de negocio y en la base de datos, como ya advierte la Fase 1 (sección 5.2). Axum es un marco para servicios web en Rust construido sobre Tokio y Tower (Axum, s. f.); Tokio es un entorno de ejecución asíncrono para Rust que permite atender muchas conexiones de entrada y salida con un número reducido de hilos (Tokio, s. f.). Este modelo se vincula con el problema de agotamiento de hilos descrito en la Fase 1 (sección 1.2.2.3), aunque su efecto en este sistema es una hipótesis a medir y no un resultado.

**Apache CouchDB.** CouchDB es una base de datos documental que almacena documentos JSON y expone una API HTTP (Apache CouchDB, s. f.-b). Usa control de versiones multiversión mediante revisiones, sin bloqueos de lectura, y se describe como un sistema de consistencia eventual en su configuración distribuida (Apache CouchDB, s. f.-c; Vogels, 2009). Su protocolo de replicación permite sincronizar bases de datos entre instancias y puede generar revisiones en conflicto que deben resolverse (Apache CouchDB, s. f.-d, s. f.-e). Su esquema flexible permite almacenar documentos de distinta forma, como cabañas, recorridos y paquetes. El sistema vigente accede a CouchDB mediante la API HTTP desde el backend en Rust; el protocolo de replicación no se utiliza para sincronizar el navegador con el servidor.

### 2.2.7. Documentación técnica oficial utilizada como complemento

| Fuente | Aporte | Uso en el proyecto |
|---|---|---|
| Apache CouchDB (s. f.-a), *Documents* | Describe los documentos, el uso de `_id` y `_rev` y los conflictos de versión | Sustenta la explicación del control de concurrencia optimista |
| Apache CouchDB (s. f.-b), *Introduction to the HTTP API* | Describe la interfaz HTTP/JSON de la base de datos | Sustenta la comunicación entre el backend en Rust y CouchDB |
| Apache CouchDB (s. f.-c), *Eventual consistency* | Explica el modelo de consistencia de CouchDB | Marco conceptual de la consistencia de los datos |
| Apache CouchDB (s. f.-d), *Replication protocol* | Describe el protocolo de replicación: comparación de revisiones, transferencia de documentos faltantes y manejo de conflictos | Referencia conceptual; el protocolo no se emplea entre el navegador y el servidor |
| Apache CouchDB (s. f.-e), *Replication and conflict model* | Explica cómo se producen y resuelven los conflictos de revisión | Referencia conceptual de las alternativas no adoptadas |
| MDN (s. f.-a, s. f.-b, s. f.-c) y W3C (s. f.-a, s. f.-b) | Describen las PWA, IndexedDB, las cuotas de almacenamiento y los *service workers* | Fundamento del cliente web y del almacenamiento local |
| MDN (2024), *Background Synchronization API* | Define una API de sincronización en segundo plano y su disponibilidad por navegador, con soporte limitado | Referencia de una alternativa disponible; **no se afirma que el sistema la utilice**, pues el envío de pendientes se describe como una cola HTTP con idempotencia |
| Fielding et al. (2022), *HTTP Semantics* (RFC 9110) | Define la semántica de los métodos HTTP, incluidos los idempotentes, y los códigos de respuesta | Fundamento del reintento y del manejo de conflictos |
| Axum (s. f.) y Tokio (s. f.) | Describen el marco web y el entorno asíncrono utilizados en el backend | Descripción de la tecnología del backend |
| Vite (s. f.) y Microsoft (s. f.) | Describen la herramienta de construcción y el lenguaje del cliente | Descripción de la tecnología del cliente |
| Stripe (s. f.), *Idempotent requests* | Documenta una práctica industrial de claves de idempotencia | Ilustración del patrón; no es evidencia académica |

### 2.2.8. Correspondencia entre la fundamentación y el sistema

La siguiente tabla distingue lo que el sistema documentado utiliza de lo que se conserva solo como referencia conceptual, con el fin de no presentar como funcionalidad implementada algo que no lo esté.

| Elemento | Estado en este documento | Fundamentación |
|---|---|---|
| PWA con TypeScript y Vite | Componente del sistema vigente | Biørn-Hansen et al. (2017); Majchrzak et al. (2018); MDN (s. f.-a) |
| Almacenamiento local en IndexedDB | Componente del sistema vigente | W3C (s. f.-a); MDN (s. f.-b); Kleppmann et al. (2019) |
| Cola HTTP de solicitudes pendientes con idempotencia | Mecanismo del sistema vigente | Helland (2012); Fielding et al. (2022) |
| API REST en Rust con Axum | Componente del sistema vigente | Fielding (2000); Axum (s. f.); Tokio (s. f.) |
| Apache CouchDB como base de datos | Componente del sistema vigente, accedido desde el backend por HTTP | Apache CouchDB (s. f.-a, s. f.-b) |
| Control de concurrencia optimista (`_rev`, HTTP 409) | Propiedad de CouchDB descrita como fundamento; **su uso concreto en el código debe verificarse en el repositorio** | Kung y Robinson (1981); Apache CouchDB (s. f.-a) |
| Replicación de CouchDB entre navegador y servidor | **No utilizada** en la sincronización cliente–servidor; solo marco conceptual | Apache CouchDB (s. f.-d) |
| Background Synchronization API | **No se afirma su uso**; se menciona como alternativa disponible | MDN (2024) |
| CRDT | **No utilizados**; alternativa conceptual | Shapiro et al. (2011); Kleppmann y Beresford (2017) |

### 2.2.9. Síntesis de la matriz

1. **Hay buena base conceptual** sobre bases NoSQL, consistencia eventual, control de concurrencia optimista, idempotencia y offline-first (Cattell, 2011; DeCandia et al., 2007; Abadi, 2012; Vogels, 2009; Kung y Robinson, 1981; Helland, 2012; Kleppmann et al., 2019).
2. **La literatura académica sobre PWA localizada** se centra en el desarrollo multiplataforma (Biørn-Hansen et al., 2017; Majchrzak et al., 2018), no en la resiliencia ante conectividad intermitente ni en sistemas de reservas.
3. **La evidencia arbitrada sobre Rust** que se localizó se refiere a eficiencia en programas de referencia, seguridad de memoria y corrección formal (Pereira et al., 2017; Qin et al., 2020; Jung et al., 2018), no a servicios web conectados con bases documentales.
4. **Las fuentes sobre idempotencia** son conceptuales o de práctica industrial (Helland, 2012; Stripe, s. f.); no se localizaron mediciones de su efecto en una PWA con conectividad degradada.
5. **Ninguna de las fuentes seleccionadas combina** Rust, CouchDB y una PWA con persistencia local y cola de solicitudes en una misma evaluación.

---

## 2.3. Identificación de la brecha de investigación

### 2.3.1. Lo que demuestran las investigaciones consultadas

| Aspecto | Qué respalda la literatura | Fuentes |
|---|---|---|
| Consistencia eventual y disponibilidad | Es un compromiso de diseño legítimo y estudiado en sistemas replicados; existen compromisos entre latencia y consistencia incluso sin particiones | DeCandia et al. (2007); Abadi (2012); Vogels (2009) |
| Modelos de datos NoSQL | Los almacenes documentales son una categoría reconocida, con distintos mecanismos de replicación y consistencia | Cattell (2011) |
| PWA | Son una alternativa de desarrollo multiplataforma basada en estándares web, con capacidades que dependen del navegador | Biørn-Hansen et al. (2017); Majchrzak et al. (2018) |
| Offline-first/local-first | Mantener datos en el dispositivo y sincronizar después es un enfoque deseable, pero ninguna tecnología cubre todos los ideales y persisten retos | Kleppmann et al. (2019) |
| Idempotencia | Es un requisito para tolerar mensajes repetidos en sistemas distribuidos | Helland (2012) |
| Concurrencia optimista | Es un método de control de concurrencia sin bloqueos, adecuado cuando los conflictos son poco frecuentes | Kung y Robinson (1981) |
| Replicación con revisiones y conflictos | El enfoque MVCC con árboles de revisión de CouchDB ha servido de base para otros trabajos, y existen alternativas basadas en CRDT | Brocco et al. (2020); Shapiro et al. (2011); Kleppmann y Beresford (2017) |
| Eficiencia de Rust | En programas de referencia, Rust se ubica entre los lenguajes más eficientes en energía y tiempo | Pereira et al. (2017) |
| Seguridad de Rust | Su sistema de tipos tiene fundamentos formales; aun así, `unsafe` y la concurrencia siguen produciendo errores en programas reales | Jung et al. (2018); Qin et al. (2020) |

### 2.3.2. Aspectos no suficientemente estudiados en los antecedentes

A partir de las fuentes seleccionadas (y sujeto a lo que arroje la búsqueda completa propuesta en la sección 2.1), se identifican las siguientes carencias:

1. **Rendimiento operativo de un backend Rust frente a CouchDB.** Los estudios de eficiencia de Rust usan programas de cómputo (Pereira et al., 2017) y no cargas de un servicio REST que delega el almacenamiento a una base documental por HTTP. No se encontró en las fuentes arbitradas revisadas una medición de throughput y latencia de esa configuración.
2. **Consumo de recursos de la combinación completa.** Brocco et al. (2020) reportan memoria y tiempo para una biblioteca de replicación, pero no para un backend con CouchDB. Falta información sobre CPU y RAM de un servidor Rust con CouchDB bajo carga.
3. **Cola de solicitudes con idempotencia bajo red degradada.** La literatura sobre idempotencia y reintentos es conceptual o de práctica industrial (Helland, 2012; Stripe, s. f.), y la de PWA se centra en el desarrollo multiplataforma (Biørn-Hansen et al., 2017; Majchrzak et al., 2018). No se localizaron mediciones reproducibles de latencia de recuperación, duplicados evitados y tasa de errores de una PWA que reenvía operaciones pendientes con latencia, pérdida de paquetes y ancho de banda limitados.
4. **Comparación contra un backend monolítico tradicional en iguales condiciones.** Las fuentes seleccionadas no ofrecen una comparación controlada de este tipo con las mismas cargas, volumen de datos e infraestructura.
5. **Aplicación a sistemas de gestión de micronegocios.** Los antecedentes tratan de sistemas genéricos o de colaboración; no se encontraron estudios arbitrados que evalúen estas tecnologías en reservas para micronegocios turísticos rurales.
6. **Reservas concurrentes sobre un recurso finito.** La Fase 1 reconoce que la seguridad de Rust no evita por sí sola la duplicación de reservas. Los antecedentes sobre control optimista (Kung y Robinson, 1981) y consistencia eventual muestran el compromiso general, pero no cómo diseñar y medir la integridad de cupos sobre CouchDB con clientes que envían operaciones tras una desconexión.

### 2.3.3. Oportunidad de investigación y pertinencia del proyecto

Lo que sigue **no está demostrado por la literatura consultada**; constituye la oportunidad que el proyecto se propone explorar:

- **Oportunidad 1.** Medir, en un entorno Docker reproducible, el throughput, la latencia y el consumo de RAM y CPU de un backend Rust con Axum que interactúa con Apache CouchDB, frente a un backend monolítico de referencia.
- **Oportunidad 2.** Cuantificar la latencia de recuperación y la tasa de errores del reenvío de solicitudes pendientes bajo conectividad limitada, pérdida de paquetes e interrupciones temporales, con una PWA que conserva las operaciones en IndexedDB.
- **Oportunidad 3.** Registrar los rechazos por conflicto de versión y los reintentos con idempotencia como parte de las métricas, evaluando si se evitan las reservas duplicadas.
- **Oportunidad 4.** Aportar un caso contextualizado en el ecoturismo rural salvadoreño, cuya bibliografía técnica es escasa.

**Pertinencia.** El proyecto no pretende introducir una tecnología nueva ni demostrar que nadie haya estudiado estas piezas por separado, afirmación que la búsqueda en cuatro bases no podría sostener de forma absoluta. Su aporte es **comparativo y contextual**: producir evidencia medida y reproducible sobre una combinación de tecnologías cuya evaluación conjunta no se encontró en las fuentes revisadas.

### 2.3.4. Límites y precauciones

- La ventaja de Rust sobre otras alternativas **no puede asumirse**. Si el cuello de botella se ubica en CouchDB, la red o la serialización JSON, el lenguaje del backend podría tener un efecto limitado. Ese es precisamente un resultado que las pruebas deben determinar.
- Los resultados de laboratorio en Docker **no equivalen** a mediciones en campo en negocios turísticos salvadoreños, tal como declara la nota metodológica de la Fase 1.
- Las metas de la sección 4.3 de la Fase 1 (por ejemplo, 10 documentos por segundo, p95 inferior a 500 ms, 95 % de sincronizaciones correctas) **son propuestas iniciales**, no se desprenden de los antecedentes y no deben presentarse como umbrales de la literatura.
- La idempotencia y el control optimista reducen el riesgo de duplicados y de sobrescrituras, pero **no deben presentarse como garantía de integridad** mientras no se midan en las pruebas.
- IndexedDB está sujeto a cuotas y a posible desalojo por parte del navegador (MDN, s. f.-c); la persistencia local no equivale a una garantía absoluta de conservación de los datos.
- Debe definirse con precisión qué se entiende por «backend monolítico tradicional» (lenguaje, base de datos y modelo de concurrencia), pues de esa definición depende la validez de la comparación.

---

## Nota de verificación para el equipo

Antes de entregar el documento, se recomienda:

1. Ejecutar las cadenas de la sección 2.1 en IEEE Xplore, ACM Digital Library, ScienceDirect y Scopus, y registrar la fecha y el número de resultados. Mientras no se haga, la sección 2.1 debe presentarse como protocolo propuesto.
2. Confirmar en cada repositorio los datos bibliográficos (volumen, páginas, DOI) de las referencias y revisar que cada afirmación de la matriz coincida con el texto completo de la fuente, en particular las de Kung y Robinson (1981), Vogels (2009), Fielding (2000) y Fielding et al. (2022), cuya redacción aquí es un resumen general.
3. Contrastar la sección 2.2.8 con el repositorio: confirmar el nombre y el manejo de la clave de idempotencia, si el backend utiliza `_rev` y las respuestas 409 de CouchDB, y si el cliente emplea o no la Background Synchronization API. Ajustar la tabla según lo que el código haga realmente.
4. Verificar que las URL de la documentación oficial (CouchDB, W3C, MDN, Axum, Tokio, Vite, TypeScript, Stripe) sigan vigentes y registrar la fecha de consulta.
5. Ampliar la matriz con los trabajos adicionales que arroje la búsqueda, en particular estudios sobre CouchDB y sobre servicios web en Rust que cumplan los criterios CI1–CI5.

---

## Referencias

Abadi, D. (2012). Consistency tradeoffs in modern distributed database system design: CAP is only part of the story. *Computer, 45*(2), 37–42. https://doi.org/10.1109/MC.2012.33

Apache CouchDB. (s. f.-a). *Documents*. Apache Software Foundation. https://docs.couchdb.org/en/stable/api/document/common.html

Apache CouchDB. (s. f.-b). *Introduction to the HTTP API*. Apache Software Foundation. https://docs.couchdb.org/en/stable/intro/api.html

Apache CouchDB. (s. f.-c). *Eventual consistency*. Apache Software Foundation. https://docs.couchdb.org/en/stable/intro/consistency.html

Apache CouchDB. (s. f.-d). *Replication protocol*. Apache Software Foundation. https://docs.couchdb.org/en/stable/replication/protocol.html

Apache CouchDB. (s. f.-e). *Replication and conflict model*. Apache Software Foundation. https://docs.couchdb.org/en/stable/replication/conflicts.html

Axum. (s. f.). *axum: Web application framework that focuses on ergonomics and modularity*. docs.rs. https://docs.rs/axum/latest/axum/

Biørn-Hansen, A., Majchrzak, T. A., y Grønli, T.-M. (2017). Progressive web apps: The possible web-native unifier for mobile development. En *Proceedings of the 13th International Conference on Web Information Systems and Technologies (WEBIST 2017)* (pp. 344–351). SciTePress. https://doi.org/10.5220/0006353703440351

Brocco, A., Ceppi, P., y Sinigaglia, L. (2020). libJoTS: JSON that syncs!? En *Proceedings of the 28th Italian Symposium on Advanced Database Systems (SEBD 2020)* (CEUR Workshop Proceedings, Vol. 2646). https://ceur-ws.org/Vol-2646/06-paper.pdf

Cattell, R. (2011). Scalable SQL and NoSQL data stores. *ACM SIGMOD Record, 39*(4), 12–27.

DeCandia, G., Hastorun, D., Jampani, M., Kakulapati, G., Lakshman, A., Pilchin, A., Sivasubramanian, S., Vosshall, P., y Vogels, W. (2007). Dynamo: Amazon's highly available key-value store. En *Proceedings of the 21st ACM Symposium on Operating Systems Principles (SOSP '07)* (pp. 205–220). ACM. https://doi.org/10.1145/1294261.1294281

Fielding, R. T. (2000). *Architectural styles and the design of network-based software architectures* [Tesis doctoral, University of California, Irvine]. https://ics.uci.edu/~fielding/pubs/dissertation/top.htm

Fielding, R. T., Nottingham, M., y Reschke, J. (Eds.). (2022). *HTTP semantics* (RFC 9110). Internet Engineering Task Force. https://www.rfc-editor.org/info/rfc9110

Helland, P. (2012). Idempotence is not a medical condition. *ACM Queue, 10*(4), 30–46. https://doi.org/10.1145/2181796.2187821

Jung, R., Jourdan, J.-H., Krebbers, R., y Dreyer, D. (2018). RustBelt: Securing the foundations of the Rust programming language. *Proceedings of the ACM on Programming Languages, 2*(POPL), Artículo 66. https://doi.org/10.1145/3158154

Klabnik, S., y Nichols, C. (s. f.). *The Rust programming language*. https://doc.rust-lang.org/book/

Kleppmann, M., y Beresford, A. R. (2017). A conflict-free replicated JSON datatype. *IEEE Transactions on Parallel and Distributed Systems, 28*(10), 2733–2746. https://doi.org/10.1109/TPDS.2017.2697382

Kleppmann, M., Wiggins, A., van Hardenberg, P., y McGranaghan, M. (2019). Local-first software: You own your data, in spite of the cloud. En *Proceedings of the 2019 ACM SIGPLAN International Symposium on New Ideas, New Paradigms, and Reflections on Programming and Software (Onward! 2019)* (pp. 154–178). ACM. https://doi.org/10.1145/3359591.3359737

Kung, H. T., y Robinson, J. T. (1981). On optimistic methods for concurrency control. *ACM Transactions on Database Systems, 6*(2), 213–226. https://doi.org/10.1145/319566.319567

Majchrzak, T. A., Biørn-Hansen, A., y Grønli, T.-M. (2018). Progressive web apps: The definite approach to cross-platform development? En *Proceedings of the 51st Hawaii International Conference on System Sciences (HICSS 2018)*. https://doi.org/10.24251/HICSS.2018.718

Microsoft. (s. f.). *TypeScript documentation*. https://www.typescriptlang.org/docs/

Mozilla Developer Network. (s. f.-a). *Progressive web apps*. MDN Web Docs. https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps

Mozilla Developer Network. (s. f.-b). *IndexedDB API*. MDN Web Docs. https://developer.mozilla.org/en-US/docs/Web/API/IndexedDB_API

Mozilla Developer Network. (s. f.-c). *Storage quotas and eviction criteria*. MDN Web Docs. https://developer.mozilla.org/en-US/docs/Web/API/Storage_API/Storage_quotas_and_eviction_criteria

Mozilla Developer Network. (2024). *Background Synchronization API*. MDN Web Docs. https://developer.mozilla.org/en-US/docs/Web/API/Background_Synchronization_API

Pereira, R., Couto, M., Ribeiro, F., Rua, R., Cunha, J., Fernandes, J. P., y Saraiva, J. (2017). Energy efficiency across programming languages: How do energy, time, and memory relate? En *Proceedings of the 10th ACM SIGPLAN International Conference on Software Language Engineering (SLE 2017)* (pp. 256–267). ACM. https://doi.org/10.1145/3136014.3136031

Qin, B., Chen, Y., Yu, Z., Song, L., y Zhang, Y. (2020). Understanding memory and thread safety practices and issues in real-world Rust programs. En *Proceedings of the 41st ACM SIGPLAN Conference on Programming Language Design and Implementation (PLDI 2020)* (pp. 763–779). ACM. https://doi.org/10.1145/3385412.3386036

Shapiro, M., Preguiça, N., Baquero, C., y Zawirski, M. (2011). Conflict-free replicated data types. En X. Défago, F. Petit, y V. Villain (Eds.), *Stabilization, Safety, and Security of Distributed Systems (SSS 2011)* (Lecture Notes in Computer Science, Vol. 6976, pp. 386–400). Springer. https://doi.org/10.1007/978-3-642-24550-3_29

Stripe. (s. f.). *Idempotent requests*. Stripe API Reference. https://docs.stripe.com/api/idempotent_requests

Tokio. (s. f.). *Tokio: An asynchronous Rust runtime*. https://tokio.rs/

Vite. (s. f.). *Getting started*. https://vite.dev/guide/

Vogels, W. (2009). Eventually consistent. *Communications of the ACM, 52*(1), 40–44. https://doi.org/10.1145/1435417.1435432

World Wide Web Consortium. (s. f.-a). *Indexed Database API 3.0*. W3C. https://www.w3.org/TR/IndexedDB/

World Wide Web Consortium. (s. f.-b). *Service workers*. W3C. https://www.w3.org/TR/service-workers/
