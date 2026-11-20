# Fase 2: Estado del Arte y Fundamentación Científica

**Proyecto:** Plataforma de reservas y experiencias para micronegocios de ecoturismo local
**Asignatura:** Bases de Datos II — Universidad de El Salvador, Facultad Multidisciplinaria de Occidente
**Arquitectura de referencia (definida en la Fase 1):** backend exclusivo en Rust · Apache CouchDB · cliente web en TypeScript/Node.js · enfoque offline-first · Docker y Docker Compose

> **Nota de alcance.** Este documento no repite la Fase 1 ni modifica sus decisiones tecnológicas. Se limita a situar el proyecto dentro de la literatura existente. No se reportan resultados experimentales propios: las metas de la sección 4.3 de la Fase 1 siguen siendo metas iniciales por validar.

---

## 2.1. Estrategia de búsqueda bibliográfica avanzada

### 2.1.1. Enfoque general

La búsqueda se organiza en cuatro ejes conceptuales derivados de la pregunta técnica de la Fase 1:

| Eje | Concepto central | Relación con el proyecto |
|---|---|---|
| E1 | Bases de datos NoSQL documentales y distribuidas | Justifica el uso de Apache CouchDB |
| E2 | Rendimiento, eficiencia y seguridad de lenguajes compilados (Rust) | Justifica el backend en Rust |
| E3 | Arquitecturas offline-first / local-first | Justifica la persistencia local en el cliente web (TypeScript/Node.js, PWA, IndexedDB) |
| E4 | Replicación multidireccional, consistencia eventual y resolución de conflictos | Sustenta la sincronización mediante el Couch Replication Protocol |

Se emplea una estrategia de búsqueda por bloques: cada eje se expresa como un bloque de sinónimos unidos por `OR`, y los bloques se combinan con `AND`. Los términos se formulan en inglés porque es el idioma predominante de las bases consultadas; los términos en español se usan solo para búsquedas complementarias de contexto local.

### 2.1.2. Bloques de términos

| Bloque | Términos (unidos con OR) |
|---|---|
| B1 – Base de datos | `"Apache CouchDB"` OR `CouchDB` OR `PouchDB` OR `"document-oriented database"` OR `"NoSQL database"` OR `"document store"` |
| B2 – Backend | `Rust` OR `"Rust backend"` OR `"Rust web"` OR `"compiled language"` OR `"high performance backend"` OR `"memory safety"` |
| B3 – Cliente | `TypeScript` OR `"Node.js"` OR `"progressive web app"` OR `PWA` OR `IndexedDB` OR `"service worker"` |
| B4 – Offline y sincronización | `"offline-first"` OR `"local-first"` OR `"data synchronization"` OR `"multi-master replication"` OR `"eventual consistency"` OR `"conflict resolution"` OR `CRDT` |
| B5 – Contexto | `"intermittent connectivity"` OR `"unreliable network"` OR `"low bandwidth"` OR `"rural"` OR `"small business"` OR `tourism` |

### 2.1.3. Cadenas booleanas

**Cadena adaptada de partida.** La cadena inicial sugerida contemplaba Flutter. Se ajusta a la arquitectura definitiva, priorizando TypeScript y Node.js:

```text
("Apache CouchDB" OR "offline-first databases")
AND ("Rust backend" OR "high performance backend")
AND ("TypeScript" OR "Node.js")
```

**Cadena principal (C1)**, que combina los cuatro ejes:

```text
("Apache CouchDB" OR CouchDB OR PouchDB OR "document-oriented database" OR "NoSQL database")
AND ("offline-first" OR "local-first" OR "data synchronization" OR "multi-master replication")
AND (Rust OR "Rust backend" OR "compiled language" OR "high performance backend")
AND (TypeScript OR "Node.js" OR "progressive web app" OR IndexedDB)
```

Dado que la intersección de cuatro bloques puede arrojar muy pocos resultados, la cadena principal se complementa con cadenas por eje y por pares:

| Código | Propósito | Cadena |
|---|---|---|
| C2 | E1 + E4: CouchDB y replicación | `(CouchDB OR PouchDB OR "document-oriented database") AND ("multi-master replication" OR "eventual consistency" OR "conflict resolution")` |
| C3 | E2: Rust y rendimiento | `(Rust OR "Rust programming language") AND (performance OR "memory safety" OR "energy efficiency" OR "concurrency" OR "web server")` |
| C4 | E3: offline-first en la web | `("offline-first" OR "local-first") AND ("progressive web app" OR IndexedDB OR "service worker" OR TypeScript OR "Node.js")` |
| C5 | E4: sincronización | `("data replication" OR "data synchronization") AND (CRDT OR "eventual consistency" OR "conflict-free" OR "revision tree")` |
| C6 | Brecha: Rust + base de datos documental | `Rust AND (CouchDB OR "document database" OR NoSQL) AND (benchmark OR "performance evaluation" OR "resource consumption")` |
| C7 | Contexto de aplicación | `("offline-first" OR "intermittent connectivity") AND ("small business" OR tourism OR rural OR "developing countries")` |

### 2.1.3.1. Adaptación de la sintaxis por repositorio

Cada plataforma tiene su propia sintaxis y límites de operadores, por lo que las cadenas deben reescribirse y registrarse tal como se ejecuten:

| Repositorio | Campos de búsqueda sugeridos | Observaciones |
|---|---|---|
| **IEEE Xplore** | Búsqueda de comando: `("All Metadata":"CouchDB" OR "All Metadata":"NoSQL") AND ...`, o búsqueda avanzada por título, resumen y palabras clave | Filtrar por rango de años y tipo de contenido (conferencias, revistas) |
| **ACM Digital Library** | `[Abstract: ...] AND [Title: ...]`; búsqueda avanzada | Útil para trabajos de sistemas, bases de datos y lenguajes (SIGMOD, PLDI, POPL, Onward!) |
| **ScienceDirect** | Campos *Title, abstract or author-specified keywords* | Limita el número de operadores booleanos por campo; conviene dividir las cadenas largas en varias consultas |
| **Scopus** | `TITLE-ABS-KEY( ... ) AND PUBYEAR > 2014` | Permite combinar bloques por campo y exportar la metadata para depuración de duplicados |

> Los resultados de cada consulta (número de registros, fecha de ejecución y filtros aplicados) deberán registrarse en una bitácora de búsqueda. Este documento no incluye esas cifras porque la búsqueda sistemática en las cuatro bases aún debe ejecutarse y documentarse por el equipo.

### 2.1.4. Delimitación temática y temporal

- **Temática:** bases de datos documentales y NoSQL distribuidas; replicación multimaestro y consistencia eventual; arquitecturas offline-first/local-first en la web; rendimiento, uso de recursos y seguridad de Rust en servicios de backend; sistemas de reservas o gestión para pequeñas empresas con conectividad limitada.
- **Temporal:** publicaciones de **2015 a 2026**, ya que Rust alcanzó su primera versión estable en 2015 y el desarrollo de aplicaciones web progresivas se consolidó después. Se admiten como **excepción las obras fundacionales** (por ejemplo, sobre consistencia eventual o replicación), debidamente justificadas.
- **Idioma:** inglés y español.
- **Tipo de fuente:** artículos de revistas y conferencias arbitradas como fuente principal; documentación técnica oficial (Apache CouchDB, PouchDB, MDN) como fuente complementaria para describir el comportamiento de las tecnologías.

### 2.1.5. Criterios de inclusión y exclusión

| Criterios de inclusión | Criterios de exclusión |
|---|---|
| **CI1.** Publicación arbitrada (revista o conferencia) o documentación técnica oficial. | **CE1.** Entradas de blog, foros o comparativas sin metodología verificable (incluidas las de plataformas como DEV Community o Medium). |
| **CI2.** Aborda al menos uno de los ejes E1–E4. | **CE2.** Textos que mencionan las tecnologías de forma tangencial, sin análisis. |
| **CI3.** Describe un método, un modelo formal o un experimento reproducible. | **CE3.** Publicaciones duplicadas o versiones previas de un trabajo ya incluido. |
| **CI4.** Está en el rango temporal definido o es una obra fundacional justificada. | **CE4.** Documentos sin acceso al texto completo o sin identificadores verificables (DOI, ISBN, URL estable). |
| **CI5.** Está en inglés o español. | **CE5.** Trabajos centrados exclusivamente en tecnologías excluidas por la Fase 1 sin aporte conceptual transferible. |

**Procedimiento de selección:** (1) ejecutar las cadenas en los cuatro repositorios; (2) eliminar duplicados; (3) cribado por título y resumen; (4) lectura completa de los candidatos; (5) verificación de que cada afirmación del documento esté respaldada por la fuente citada; (6) registro del flujo de selección.

> **Observación sobre la literatura de Rust.** Durante la exploración preliminar, la mayor parte de las comparaciones de rendimiento de servidores web en Rust frente a Node.js o Go corresponde a entradas de blog sin método reproducible, que se excluyen por CE1. En cambio, existen estudios arbitrados sobre eficiencia energética, seguridad de memoria y corrección formal de Rust, que son los que se incorporan a la matriz.

---

## 2.2. Matriz de estudios antecedentes

> **Criterio de lectura.** La columna de resultados resume únicamente lo que cada fuente declara. La columna de relación con el proyecto indica la utilidad del estudio para nuestra investigación, sin atribuirle hallazgos que la fuente no contiene.

### 2.2.1. Bases de datos NoSQL distribuidas

| Autor y año | Título | Objetivo | Metodología | Tecnologías | Resultados principales | Limitaciones | Relación con nuestro proyecto |
|---|---|---|---|---|---|---|---|
| Cattell (2011) | *Scalable SQL and NoSQL data stores* | Examinar las características de almacenes de datos SQL y NoSQL escalables | Revisión comparativa de más de veinte sistemas, clasificados por modelo de datos y por características como replicación y consistencia | Almacenes clave-valor, documentales, de registros extensibles y SQL escalables | Describe los modelos de datos y los compromisos de diseño (replicación, consistencia, concurrencia) entre sistemas | Es un estudio descriptivo, sin pruebas de rendimiento propias; los sistemas analizados han evolucionado desde su publicación | Ofrece el marco conceptual para ubicar a CouchDB como almacén documental con replicación |
| DeCandia et al. (2007) | *Dynamo: Amazon's highly available key-value store* | Diseñar un almacén altamente disponible para los servicios de Amazon | Diseño e implementación del sistema, con experiencia operativa en producción | Dynamo; hashing consistente, relojes vectoriales, consistencia eventual | Muestra que es viable sacrificar consistencia fuerte para ganar disponibilidad en un sistema replicado de gran escala | Sistema propietario de clave-valor; no es documental ni contempla clientes con almacenamiento local; el contexto es de centros de datos | Antecedente de la consistencia eventual y la detección de versiones concurrentes que también están presentes en la replicación de CouchDB |
| Abadi (2012) | *Consistency tradeoffs in modern distributed database system design: CAP is only part of the story* | Plantear que el compromiso entre consistencia y latencia existe aun sin particiones de red | Análisis conceptual; propone el modelo PACELC | Sistemas distribuidos replicados (análisis conceptual) | Distingue el compromiso ante particiones (disponibilidad frente a consistencia) del compromiso en operación normal (latencia frente a consistencia) | Propuesta teórica sin evaluación experimental | Sirve para interpretar la latencia y la consistencia que se medirán en las pruebas bajo red degradada |

### 2.2.2. Optimización de backend mediante lenguajes compilados (Rust)

| Autor y año | Título | Objetivo | Metodología | Tecnologías | Resultados principales | Limitaciones | Relación con nuestro proyecto |
|---|---|---|---|---|---|---|---|
| Pereira et al. (2017) | *Energy efficiency across programming languages: How do energy, time, and memory relate?* | Comparar el consumo de energía, el tiempo de ejecución y el uso de memoria entre lenguajes | Medición experimental con problemas del Computer Language Benchmarks Game en 27 lenguajes | Lenguajes compilados, interpretados y de máquina virtual, entre ellos Rust | Los lenguajes compilados tienden a ser más eficientes en energía y tiempo; Rust figura entre los más eficientes del conjunto estudiado | Usa programas de referencia de cómputo; no mide servidores web ni acceso a bases de datos | Respalda de forma general la expectativa de eficiencia de Rust, pero no la demuestra para un servicio REST con CouchDB |
| Qin et al. (2020) | *Understanding memory and thread safety practices and issues in real-world Rust programs* | Caracterizar el uso de código `unsafe` y los errores de memoria y concurrencia en Rust | Estudio empírico de proyectos reales de Rust y de errores publicados en ellos | Rust, `unsafe`, mecanismos de propiedad y préstamos | Documenta cómo se usa `unsafe` y qué clases de errores de memoria y de concurrencia siguen apareciendo en programas reales | Se centra en la corrección y no en el rendimiento; la muestra se limita a ciertos proyectos | Matiza la justificación de la Fase 1: la seguridad de Rust reduce, pero no elimina, los errores de concurrencia |
| Jung et al. (2018) | *RustBelt: Securing the foundations of the Rust programming language* | Demostrar formalmente la solidez del sistema de tipos de Rust | Modelo formal (λRust) con demostración mecanizada en Coq, incluyendo bibliotecas que usan `unsafe` | Rust, lógica de separación, Coq | Prueba la seguridad de un subconjunto representativo del lenguaje y de varias abstracciones de su biblioteca estándar | Cubre un subconjunto del lenguaje; no evalúa rendimiento | Fundamenta teóricamente la garantía de seguridad de memoria invocada en la Fase 1 |

### 2.2.3. Arquitecturas offline-first

| Autor y año | Título | Objetivo | Metodología | Tecnologías | Resultados principales | Limitaciones | Relación con nuestro proyecto |
|---|---|---|---|---|---|---|---|
| Kleppmann et al. (2019) | *Local-first software: You own your data, in spite of the cloud* | Proponer ideales de diseño para aplicaciones que conservan los datos en el dispositivo del usuario y colaboran | Ensayo de diseño; contrasta enfoques existentes con siete ideales y presenta prototipos | CRDT, almacenamiento local, sincronización entre dispositivos | Muestra que ninguna de las tecnologías analizadas cumple simultáneamente todos los ideales y expone los retos pendientes | Trabajo conceptual, sin evaluación cuantitativa del rendimiento | Es el principal referente teórico del enfoque offline-first/local-first adoptado en la Fase 1 |
| Brocco et al. (2020) | *libJoTS: JSON That Syncs!?* | Presentar una biblioteca para replicar de forma asíncrona y sin conexión datos JSON | Diseño de una biblioteca basada en MVCC y árboles de revisión, con pruebas de tiempo, memoria y tamaño de archivo | C/C++, JSON, MVCC; comparación con CouchDB y PouchDB | La biblioteca sincroniza datos JSON con resolución determinista de conflictos; el costo en tiempo crece linealmente con el tamaño en sus pruebas, y los autores informan un consumo de memoria elevado con archivos muy grandes | Evaluación en un solo equipo, con un flujo de edición de un documento; no es un sistema multiusuario ni usa CouchDB como base del experimento | Describe el mismo modelo de revisiones y conflictos de CouchDB y reporta métricas de tiempo y memoria comparables a las que usaremos |

### 2.2.4. Replicación y sincronización de datos distribuidos

| Autor y año | Título | Objetivo | Metodología | Tecnologías | Resultados principales | Limitaciones | Relación con nuestro proyecto |
|---|---|---|---|---|---|---|---|
| Shapiro et al. (2011) | *Conflict-free replicated data types* | Definir tipos de datos replicados que convergen sin coordinación | Formalización de CRDT con condiciones suficientes de convergencia | CRDT basados en estado y en operaciones | Establece condiciones para garantizar la convergencia eventual sin resolución central de conflictos | Es un trabajo teórico; no describe la integración con almacenes documentales concretos | Ofrece una alternativa conceptual a la resolución de conflictos por revisiones que emplea CouchDB |
| Kleppmann y Beresford (2017) | *A conflict-free replicated JSON datatype* | Diseñar un tipo de dato JSON replicado capaz de fusionar ediciones concurrentes | Diseño de un algoritmo y demostración de su convergencia | CRDT, JSON | Presenta un algoritmo que fusiona automáticamente modificaciones concurrentes sobre documentos JSON | Algoritmo y prototipo; no se evalúa en un sistema de reservas ni se compara con CouchDB | Es el referente más cercano para el manejo de conflictos sobre documentos JSON, tipo de dato central de nuestra arquitectura |

### 2.2.5. Documentación técnica oficial utilizada como complemento

Estas fuentes no son estudios empíricos. Se emplean únicamente para describir el comportamiento de las tecnologías y no para sustentar afirmaciones de rendimiento.

| Fuente | Aporte | Uso en el proyecto |
|---|---|---|
| Apache CouchDB (s. f.), *Replication protocol* | Describe el protocolo de replicación: comparación de revisiones, transferencia de documentos faltantes y manejo de conflictos | Sustenta el diseño del mecanismo de sincronización |
| PouchDB (s. f.), *Replication guide* | Explica la replicación y la sincronización bidireccional entre PouchDB y CouchDB, y el comportamiento de la replicación continua ante la pérdida de conexión | Referencia para la capa de persistencia local en el cliente |
| MDN Web Docs (2024), *Background Synchronization API* | Define la API y su disponibilidad por navegador | Ya citada en la Fase 1 para la estrategia de tres capas |

### 2.2.6. Síntesis de la matriz

1. **Hay buena base conceptual** sobre bases NoSQL distribuidas, consistencia eventual, replicación y offline-first (Cattell, 2011; DeCandia et al., 2007; Abadi, 2012; Kleppmann et al., 2019; Shapiro et al., 2011).
2. **La evidencia arbitrada sobre Rust** que se localizó se refiere a eficiencia en programas de referencia, seguridad de memoria y corrección formal (Pereira et al., 2017; Qin et al., 2020; Jung et al., 2018), no a servicios web conectados con bases documentales.
3. **Los estudios que miden tiempo y memoria en replicación JSON** son escasos y de alcance reducido (Brocco et al., 2020).
4. **Ninguna de las fuentes seleccionadas combina** Rust, CouchDB y un cliente web con persistencia local en una misma evaluación.

---

## 2.3. Identificación de la brecha de investigación

### 2.3.1. Lo que demuestran las investigaciones consultadas

| Aspecto | Qué respalda la literatura | Fuentes |
|---|---|---|
| Consistencia eventual y disponibilidad | Es un compromiso de diseño legítimo y estudiado en sistemas replicados; existen compromisos entre latencia y consistencia incluso sin particiones | DeCandia et al. (2007); Abadi (2012) |
| Modelos de datos NoSQL | Los almacenes documentales son una categoría reconocida, con distintos mecanismos de replicación y consistencia | Cattell (2011) |
| Offline-first/local-first | Mantener datos en el dispositivo y sincronizar después es un enfoque deseable, pero ninguna tecnología cubre todos los ideales y persisten retos | Kleppmann et al. (2019) |
| Replicación con revisiones y conflictos | El enfoque MVCC con árboles de revisión de CouchDB ha servido de base para otros trabajos, y existen alternativas basadas en CRDT | Brocco et al. (2020); Shapiro et al. (2011); Kleppmann y Beresford (2017) |
| Eficiencia de Rust | En programas de referencia, Rust se ubica entre los lenguajes más eficientes en energía y tiempo | Pereira et al. (2017) |
| Seguridad de Rust | Su sistema de tipos tiene fundamentos formales; aun así, `unsafe` y la concurrencia siguen produciendo errores en programas reales | Jung et al. (2018); Qin et al. (2020) |

### 2.3.2. Aspectos no suficientemente estudiados en los antecedentes

A partir de las fuentes seleccionadas (y sujeto a lo que arroje la búsqueda sistemática completa de la sección 2.1), se identifican las siguientes carencias:

1. **Rendimiento operativo de un backend Rust frente a CouchDB.** Los estudios de eficiencia de Rust usan programas de cómputo (Pereira et al., 2017) y no cargas de un servicio REST que delega el almacenamiento a una base documental por HTTP. No se encontró en las fuentes arbitradas revisadas una medición de throughput y latencia de esa configuración.
2. **Consumo de recursos de la combinación completa.** Brocco et al. (2020) reportan memoria y tiempo para una biblioteca de replicación, pero no para un backend con CouchDB. Falta información sobre CPU y RAM de un servidor Rust durante ráfagas de sincronización.
3. **Sincronización multidireccional bajo red degradada.** Los trabajos sobre offline-first son en su mayoría conceptuales (Kleppmann et al., 2019) o algorítmicos (Shapiro et al., 2011; Kleppmann y Beresford, 2017). No se localizaron mediciones reproducibles de latencia de recuperación y tasa de errores de sincronización con latencia, pérdida de paquetes y ancho de banda limitados.
4. **Comparación contra un backend monolítico tradicional en iguales condiciones.** Las fuentes seleccionadas no ofrecen una comparación controlada de este tipo con las mismas cargas, volumen de datos e infraestructura.
5. **Aplicación a sistemas de gestión de micronegocios.** Los antecedentes tratan de sistemas genéricos o de colaboración; no se encontraron estudios arbitrados que evalúen estas tecnologías en reservas para micronegocios turísticos rurales.
6. **Reservas concurrentes sobre un recurso finito.** La Fase 1 reconoce que la seguridad de Rust no evita por sí sola la duplicación de reservas. Los antecedentes sobre consistencia eventual muestran el compromiso general, pero no cómo diseñar y medir la integridad de cupos en CouchDB con réplicas desconectadas.

### 2.3.3. Oportunidad de investigación y pertinencia del proyecto

Lo que sigue **no está demostrado por la literatura consultada**; constituye la oportunidad que el proyecto se propone explorar:

- **Oportunidad 1.** Medir, en un entorno Docker reproducible, el throughput, la latencia y el consumo de RAM y CPU de un backend Rust que interactúa con Apache CouchDB, frente a un backend monolítico de referencia.
- **Oportunidad 2.** Cuantificar la latencia de recuperación y la tasa de errores de sincronización bajo conectividad limitada, pérdida de paquetes e interrupciones temporales, con un cliente TypeScript con persistencia local.
- **Oportunidad 3.** Registrar los conflictos de replicación como parte de las métricas, evaluando la estrategia definida para evitar reservas duplicadas.
- **Oportunidad 4.** Aportar un caso contextualizado en el ecoturismo rural salvadoreño, cuya bibliografía técnica es escasa.

**Pertinencia.** El proyecto no pretende introducir una tecnología nueva ni demostrar que nadie haya estudiado estas piezas por separado, afirmación que la búsqueda en cuatro bases no podría sostener de forma absoluta. Su aporte es **comparativo y contextual**: producir evidencia medida y reproducible sobre una combinación de tecnologías cuya evaluación conjunta no se encontró en las fuentes revisadas.

### 2.3.4. Límites y precauciones

- La ventaja de Rust sobre otras alternativas **no puede asumirse**. Si el cuello de botella se ubica en CouchDB, la red o la serialización JSON, el lenguaje del backend podría tener un efecto limitado. Ese es precisamente un resultado que las pruebas deben determinar.
- Los resultados de laboratorio en Docker **no equivalen** a mediciones en campo en negocios turísticos salvadoreños, tal como declara la nota metodológica de la Fase 1.
- Las metas de la sección 4.3 de la Fase 1 (por ejemplo, 10 documentos por segundo, p95 inferior a 500 ms, 95 % de sincronizaciones correctas) **son propuestas iniciales**, no se desprenden de los antecedentes y no deben presentarse como umbrales de la literatura.
- Debe definirse con precisión qué se entiende por «backend monolítico tradicional» (lenguaje, base de datos y modelo de concurrencia), pues de esa definición depende la validez de la comparación.

---

## Nota de verificación para el equipo

Antes de entregar el documento, se recomienda:

1. Ejecutar las cadenas de la sección 2.1 en IEEE Xplore, ACM Digital Library, ScienceDirect y Scopus, y registrar la fecha y el número de resultados.
2. Confirmar en cada repositorio los datos bibliográficos (volumen, páginas, DOI) de las referencias y revisar que cada afirmación de la matriz coincida con el texto completo de la fuente.
3. Ampliar la matriz con los trabajos adicionales que arroje la búsqueda sistemática, en particular estudios sobre CouchDB o PouchDB y sobre servicios web en Rust que cumplan los criterios CI1–CI5.

---

## Referencias

Abadi, D. (2012). Consistency tradeoffs in modern distributed database system design: CAP is only part of the story. *Computer, 45*(2), 37–42. https://doi.org/10.1109/MC.2012.33

Apache CouchDB. (s. f.). *Replication protocol*. Apache Software Foundation. https://docs.couchdb.org/en/stable/replication/protocol.html

Brocco, A., Ceppi, P., y Sinigaglia, L. (2020). libJoTS: JSON that syncs!? En *Proceedings of the 28th Italian Symposium on Advanced Database Systems (SEBD 2020)* (CEUR Workshop Proceedings, Vol. 2646). https://ceur-ws.org/Vol-2646/06-paper.pdf

Cattell, R. (2011). Scalable SQL and NoSQL data stores. *ACM SIGMOD Record, 39*(4), 12–27.

DeCandia, G., Hastorun, D., Jampani, M., Kakulapati, G., Lakshman, A., Pilchin, A., Sivasubramanian, S., Vosshall, P., y Vogels, W. (2007). Dynamo: Amazon's highly available key-value store. En *Proceedings of the 21st ACM Symposium on Operating Systems Principles (SOSP '07)* (pp. 205–220). ACM. https://doi.org/10.1145/1294261.1294281

Jung, R., Jourdan, J.-H., Krebbers, R., y Dreyer, D. (2018). RustBelt: Securing the foundations of the Rust programming language. *Proceedings of the ACM on Programming Languages, 2*(POPL), Artículo 66. https://doi.org/10.1145/3158154

Kleppmann, M., y Beresford, A. R. (2017). A conflict-free replicated JSON datatype. *IEEE Transactions on Parallel and Distributed Systems, 28*(10), 2733–2746. https://doi.org/10.1109/TPDS.2017.2697382

Kleppmann, M., Wiggins, A., van Hardenberg, P., y McGranaghan, M. (2019). Local-first software: You own your data, in spite of the cloud. En *Proceedings of the 2019 ACM SIGPLAN International Symposium on New Ideas, New Paradigms, and Reflections on Programming and Software (Onward! 2019)* (pp. 154–178). ACM. https://doi.org/10.1145/3359591.3359737

Mozilla Developer Network. (2024). *Background Synchronization API*. MDN Web Docs. https://developer.mozilla.org/en-US/docs/Web/API/Background_Synchronization_API

Pereira, R., Couto, M., Ribeiro, F., Rua, R., Cunha, J., Fernandes, J. P., y Saraiva, J. (2017). Energy efficiency across programming languages: How do energy, time, and memory relate? En *Proceedings of the 10th ACM SIGPLAN International Conference on Software Language Engineering (SLE 2017)* (pp. 256–267). ACM. https://doi.org/10.1145/3136014.3136031

PouchDB. (s. f.). *Replication guide*. https://pouchdb.com/guides/replication.html

Qin, B., Chen, Y., Yu, Z., Song, L., y Zhang, Y. (2020). Understanding memory and thread safety practices and issues in real-world Rust programs. En *Proceedings of the 41st ACM SIGPLAN Conference on Programming Language Design and Implementation (PLDI 2020)* (pp. 763–779). ACM. https://doi.org/10.1145/3385412.3386036

Shapiro, M., Preguiça, N., Baquero, C., y Zawirski, M. (2011). Conflict-free replicated data types. En X. Défago, F. Petit, y V. Villain (Eds.), *Stabilization, Safety, and Security of Distributed Systems (SSS 2011)* (Lecture Notes in Computer Science, Vol. 6976, pp. 386–400). Springer. https://doi.org/10.1007/978-3-642-24550-3_29
