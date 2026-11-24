> **Fase 2: Estado del Arte y Fundamentación Científica**
>
> **Proyecto:** Raíces SV — Plataforma de reservas y experiencias para micronegocios de ecoturismo local **Asignatura:** Bases de Datos II — Universidad de El Salvador, Facultad Multidisciplinaria de Occidente **Arquitectura documentada (implementación vigente):** aplicación web progresiva (PWA) desarrollada con TypeScript y Vite · almacenamiento local en IndexedDB · cola de solicitudes pendientes enviadas por HTTP con claves de idempotencia · API REST en Rust con Axum · Apache CouchDB como base de datos documental
>
> **2.1. Estrategia de búsqueda bibliográfica**
>
> **2.1.1. Alcance y estado de la búsqueda**
>
> El procedimiento descrito en esta sección es un **protocolo de búsqueda propuesto** para localizar y ampliar los antecedentes del proyecto. **No se afirma que se haya ejecutado una revisión sistemática ni una búsqueda avanzada completa en las bases de datos indicadas.** Las fuentes incluidas en este documento provienen de una selección dirigida de literatura arbitrada y de documentación técnica oficial de las tecnologías empleadas; su pertinencia se justifica en la matriz de la sección 2.2. Las cifras de resultados de cada consulta no se incluyen porque no existe una bitácora de ejecución.
>
> **2.1.2. Ejes conceptuales**
>
> La búsqueda se organiza en cinco ejes derivados de la pregunta técnica de la Fase 1 y de la arquitectura vigente:

<table>
<colgroup>
<col style="width: 3%" />
<col style="width: 51%" />
<col style="width: 45%" />
</colgroup>
<thead>
<tr class="header">
<th><strong>Eje</strong></th>
<th><blockquote>
<p><strong>Concepto central</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Relación con el proyecto</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th>E1</th>
<th><blockquote>
<p>Bases de datos NoSQL documentales, versionado y concurrencia</p>
</blockquote></th>
<th><blockquote>
<p>Justifica el uso de Apache CouchDB</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

<table>
<colgroup>
<col style="width: 4%" />
<col style="width: 50%" />
<col style="width: 45%" />
</colgroup>
<thead>
<tr class="header">
<th><strong>Eje</strong></th>
<th><blockquote>
<p><strong>Concepto central</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Relación con el proyecto</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th>E2</th>
<th><blockquote>
<p>Rendimiento, eficiencia y seguridad de lenguajes compilados (Rust) y de servicios web asíncronos</p>
</blockquote></th>
<th><blockquote>
<p>Justifica la API en Rust con Axum</p>
</blockquote></th>
</tr>
<tr class="header">
<th>E3</th>
<th><blockquote>
<p>Aplicaciones web progresivas, almacenamiento local y arquitecturas offline-first / local-first</p>
</blockquote></th>
<th><blockquote>
<p>Justifica la PWA con TypeScript/Vite y la persistencia en IndexedDB</p>
</blockquote></th>
</tr>
<tr class="odd">
<th>E4</th>
<th><blockquote>
<p>Procesamiento de solicitudes pendientes, idempotencia y control de concurrencia optimista</p>
</blockquote></th>
<th><blockquote>
<p>Sustenta el envío diferido de operaciones y la prevención de reservas duplicadas</p>
</blockquote></th>
</tr>
<tr class="header">
<th>E5</th>
<th><blockquote>
<p>Consistencia eventual, replicación y resolución de conflictos</p>
</blockquote></th>
<th><blockquote>
<p>Marco conceptual de CouchDB y de las alternativas no adoptadas (replicación, CRDT)</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

Se emplea una estrategia por bloques: cada eje se expresa como un conjunto de sinónimos unidos por OR , y los bloques se combinan con AND . Los términos se formulan en inglés por ser el idioma predominante de las bases consultadas; los términos en español se reservan para búsquedas complementarias de contexto local.

**2.1.3. Bloques de términos**

<table>
<colgroup>
<col style="width: 17%" />
<col style="width: 82%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Bloque</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Términos (unidos con OR)</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>B1 – Base de datos</p>
</blockquote></th>
<th><blockquote>
<p>"Apache CouchDB" OR CouchDB OR "document-oriented database" OR "NoSQL database" OR "document store"</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>B2 – Backend</p>
</blockquote></th>
<th><blockquote>
<p>Rust OR "Rust backend" OR Axum OR Tokio OR "asynchronous I/O" OR "memory safety" OR "web server"</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>B3 – Cliente</p>
</blockquote></th>
<th><blockquote>
<p>"progressive web app" OR PWA OR IndexedDB OR "service worker" OR "web storage" OR TypeScript</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>B4 – Offline, reintentos y concurrencia</p>
</blockquote></th>
<th><blockquote>
<p>"offline-first" OR "local-first" OR idempotence OR idempotency OR "request retry" OR "optimistic concurrency control" OR "multiversion concurrency control"</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>B5 – Consistencia</p>
</blockquote></th>
<th><blockquote>
<p>"eventual consistency" OR "data replication" OR "conflict resolution" OR CRDT OR "revision tree"</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>B6 – Contexto</p>
</blockquote></th>
<th><blockquote>
<p>"intermittent connectivity" OR "unreliable network" OR "low bandwidth" OR rural OR "small business" OR tourism</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

**2.1.4. Cadenas booleanas**

**Cadena principal (C1).** Combina los ejes de la arquitectura vigente:

("Apache CouchDB" OR CouchDB OR "document-oriented database" OR "NoSQL database")

AND ("progressive web app" OR PWA OR IndexedDB OR "service worker" OR "offline-first" OR "local-first")

AND (idempotence OR idempotency OR "optimistic concurrency control" OR "request retry")

AND (Rust OR Axum OR "memory safety" OR "web server")

<table>
<colgroup>
<col style="width: 4%" />
<col style="width: 20%" />
<col style="width: 74%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Códig o</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Propósito</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Cadena</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>C2</p>
</blockquote></th>
<th><blockquote>
<p>E1 + E5: CouchDB, versionado y consistencia</p>
</blockquote></th>
<th><blockquote>
<p>(CouchDB OR "document-oriented database") AND ("eventual consistency" OR "multiversion concurrency control" OR "conflict resolution")</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>C3</p>
</blockquote></th>
<th><blockquote>
<p>E2: Rust y servicios web</p>
</blockquote></th>
<th><blockquote>
<p>(Rust OR "Rust programming language") AND (performance OR "memory safety" OR "energy efficiency" OR concurrency OR "web server")</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>C4</p>
</blockquote></th>
<th><blockquote>
<p>E3: PWA y almacenamiento local</p>
</blockquote></th>
<th><blockquote>
<p>("progressive web app" OR PWA) AND (IndexedDB OR "service worker" OR "offline-first" OR "local-first")</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>C5</p>
</blockquote></th>
<th><blockquote>
<p>E4: idempotencia y reintentos</p>
</blockquote></th>
<th><blockquote>
<p>(idempotence OR idempotency) AND ("retry" OR "distributed systems" OR "web API" OR "REST")</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>C6</p>
</blockquote></th>
<th><blockquote>
<p>E4: concurrencia optimista</p>
</blockquote></th>
<th><blockquote>
<p>("optimistic concurrency control" OR "optimistic concurrency") AND (database OR "document store" OR "web application")</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>C7</p>
</blockquote></th>
<th><blockquote>
<p>Brecha: Rust + base de datos documental</p>
</blockquote></th>
<th><blockquote>
<p>Rust AND (CouchDB OR "document database" OR NoSQL) AND (benchmark OR "performance evaluation" OR "resource consumption")</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>C8</p>
</blockquote></th>
<th><blockquote>
<p>Contexto de aplicación</p>
</blockquote></th>
<th><blockquote>
<p>("offline-first" OR "intermittent connectivity") AND ("small business" OR tourism OR rural OR "developing countries")</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

> **2.1.5. Delimitación temática y temporal**
>
> **Temática:** bases de datos documentales y NoSQL; versionado, concurrencia optimista y consistencia eventual; PWA, almacenamiento local y arquitecturas offline-first/local-first; idempotencia y reintentos en sistemas distribuidos; rendimiento, uso de recursos y seguridad de Rust en servicios de backend; sistemas de reservas o gestión para pequeñas empresas con conectividad limitada.
>
> **Temporal:** publicaciones de **2015 a 2026**, ya que Rust alcanzó su primera versión estable en 2015 y el desarrollo de aplicaciones web progresivas se consolidó después. Se admiten como **excepción las obras fundacionales** (por ejemplo, sobre control de concurrencia optimista, consistencia eventual o el estilo arquitectónico REST), debidamente justificadas.
>
> **Tipo de fuente:** artículos de revistas y conferencias arbitradas como fuente principal; estándares y documentación técnica oficial (Apache CouchDB, W3C, IETF, MDN, Axum, Tokio, Vite) como fuente complementaria para describir el comportamiento de las tecnologías.
>
> **2.1.6. Criterios de inclusión y exclusión**

<table>
<colgroup>
<col style="width: 41%" />
<col style="width: 58%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Criterios de inclusión</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Criterios de exclusión</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p><strong>CI1.</strong> Publicación arbitrada (revista o conferencia), estándar o documentación técnica oficial.</p>
</blockquote></th>
<th><blockquote>
<p><strong>CE1.</strong> Entradas de blog, foros o comparativas sin metodología verificable (incluidas las de plataformas como DEV Community o Medium).</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p><strong>CI2.</strong> Aborda al menos uno de los ejes E1–E5.</p>
</blockquote></th>
<th><blockquote>
<p><strong>CE2.</strong> Textos que mencionan las tecnologías de forma tangencial, sin análisis.</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p><strong>CI3.</strong> Describe un método, un modelo formal, una especificación o un experimento reproducible.</p>
</blockquote></th>
<th><blockquote>
<p><strong>CE3.</strong> Publicaciones duplicadas o versiones previas de un trabajo ya incluido.</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p><strong>CI4.</strong> Está en el rango temporal definido o es una obra fundacional justificada.</p>
</blockquote></th>
<th><blockquote>
<p><strong>CE4.</strong> Documentos sin acceso al texto completo o sin identificadores verificables (DOI, ISBN, URL estable).</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p><strong>CI5.</strong> Está en inglés o español.</p>
</blockquote></th>
<th><blockquote>
<p><strong>CE5.</strong> Trabajos centrados exclusivamente en tecnologías ajenas a la arquitectura vigente, sin aporte conceptual transferible.</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

> **Procedimiento de selección propuesto:** (1) ejecutar las cadenas en los cuatro repositorios; (2) eliminar duplicados; (3) cribado por título y resumen; (4) lectura completa de los candidatos; (5) verificación de que cada afirmación del documento esté respaldada por la fuente citada; (6) registro del flujo de selección.
>
> **Observación sobre la literatura de Rust.** Las comparaciones de rendimiento de servidores web en Rust frente a otros lenguajes suelen difundirse en entradas de blog; de encontrarse sin método reproducible, deberán excluirse por CE1. Por ello, en la matriz se incorporan estudios arbitrados sobre eficiencia energética, seguridad de memoria y corrección formal de Rust, y la documentación oficial de Axum y Tokio solo para describir el diseño de estas tecnologías, no para sustentar afirmaciones de rendimiento.
>
> **2.2. Matriz de estudios antecedentes**
>
> **Criterio de lectura.** La columna de resultados resume únicamente lo que cada fuente declara. La columna de relación con el proyecto indica la utilidad del estudio para nuestra investigación, sin atribuirle hallazgos que la fuente no contiene.
>
> **2.2.1. Bases de datos NoSQL distribuidas y consistencia**

<table style="width:100%;">
<colgroup>
<col style="width: 9%" />
<col style="width: 10%" />
<col style="width: 13%" />
<col style="width: 17%" />
<col style="width: 11%" />
<col style="width: 19%" />
<col style="width: 17%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Auto r y</strong></p>
<p><strong>año</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Título</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Objetivo</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Metodología</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Tecnologías</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Resultados principales</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Relación con nuestro proyecto</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th>Cattell(2011)</th>
<th><blockquote>
<p><em>Scalable SQL and NoSQL data stores</em></p>
</blockquote></th>
<th><blockquote>
<p>Examinar las</p>
<p>características de</p>
<p>almacenes de datos SQL y NoSQL</p>
<p>escalables</p>
</blockquote></th>
<th><blockquote>
<p>Revisión comparativa de más de veinte sistemas, clasificados por modelo de datos y por características como replicación y</p>
<p>consistencia</p>
</blockquote></th>
<th><blockquote>
<p>Almacenes</p>
<p>clave-valor,</p>
<p>documentales, de registros</p>
<p>extensibles y</p>
<p>SQL escalables</p>
</blockquote></th>
<th><blockquote>
<p>Describe los modelos de datos y los compromisos de diseño (replicación,</p>
<p>consistencia, concurrencia) entre sistemas</p>
</blockquote></th>
<th><blockquote>
<p>Ofrece el marco</p>
<p>conceptual para ubicar a CouchDB como almacén documental</p>
</blockquote></th>
</tr>
<tr class="header">
<th><p>Decandiaet al.</p>
<p>(2007)</p></th>
<th><blockquote>
<p><em>Dynamo: Amazon's highly available</em></p>
<p><em>key-value store</em></p>
</blockquote></th>
<th><blockquote>
<p>Diseñar un almacén altamente disponible para los servicios de Amazon</p>
</blockquote></th>
<th><blockquote>
<p>Diseño e implementación del sistema, con</p>
<p>experiencia operativa en producción</p>
</blockquote></th>
<th><blockquote>
<p>Dynamo;</p>
<p>hashing</p>
<p>consistente,</p>
<p>relojes</p>
<p>vectoriales,</p>
<p>consistencia</p>
<p>eventual</p>
</blockquote></th>
<th><blockquote>
<p>Muestra que es viable</p>
<p>sacrificar consistencia fuerte para ganar disponibilidad en un sistema replicado de gran escala</p>
</blockquote></th>
<th><blockquote>
<p>Antecedente de la</p>
<p>consistencia eventual y de la detección de</p>
<p>versiones concurrentes, conceptos presentes en el modelo de CouchDB</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><p>Abadi</p>
<p>(2012)</p></th>
<th><blockquote>
<p><em>Consistency</em></p>
<p><em>tradeoffs in</em></p>
<p><em>modern distributed database system design: CAP is only part of the story</em></p>
</blockquote></th>
<th><blockquote>
<p>Plantear que el</p>
<p>compromiso entre</p>
<p>consistencia y latencia existe aun sin</p>
<p>particiones de red</p>
</blockquote></th>
<th><blockquote>
<p>Análisis conceptual;</p>
<p>propone el modelo</p>
<p>PACELC</p>
</blockquote></th>
<th><blockquote>
<p>Sistemas</p>
<p>distribuidos</p>
<p>replicados</p>
<p>(análisis</p>
<p>conceptual)</p>
</blockquote></th>
<th><blockquote>
<p>Distingue el compromiso ante particiones</p>
<p>(disponibilidad frente a consistencia) del</p>
<p>compromiso en operación normal (latencia frente a consistencia)</p>
</blockquote></th>
<th><blockquote>
<p>Sirve para interpretar la latencia y la consistencia que se medirán en las pruebas bajo red</p>
<p>degradada</p>
</blockquote></th>
</tr>
<tr class="header">
<th><p>Vogels</p>
<p>(2009)</p></th>
<th><blockquote>
<p><em>Eventually</em></p>
<p><em>consistent</em></p>
</blockquote></th>
<th><blockquote>
<p>Explicar los modelos de consistencia en sistemas distribuidos a gran escala y sus</p>
<p>implicaciones para el desarrollador</p>
</blockquote></th>
<th><blockquote>
<p>Artículo de práctica</p>
<p>basado en la experiencia con sistemas de gran escala</p>
</blockquote></th>
<th><blockquote>
<p>Sistemas</p>
<p>distribuidos</p>
<p>replicados;</p>
<p>modelos de</p>
<p>consistencia</p>
</blockquote></th>
<th><blockquote>
<p>Describe la consistencia eventual y sus variantes, y justifica por qué los</p>
<p>sistemas la adoptan para mantener disponibilidad</p>
</blockquote></th>
<th><blockquote>
<p>Aporta definiciones para describir el</p>
<p>comportamiento de</p>
<p>CouchDB y la visibilidad de las escrituras en el sistema</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

> **2.2.2. Backend con lenguajes compilados (Rust)**

<table>
<colgroup>
<col style="width: 7%" />
<col style="width: 11%" />
<col style="width: 14%" />
<col style="width: 15%" />
<col style="width: 11%" />
<col style="width: 19%" />
<col style="width: 21%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Autor y</strong></p>
<p><strong>año</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Título</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Objetivo</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Metodología</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Tecnologías</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Resultados principales</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Relación con nuestro</strong></p>
<p><strong>proyecto</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><p>Pereira et al.</p>
<p>(2017)</p></th>
<th><blockquote>
<p><em>Energy efficiency across programming languages: How do energy, time, and memory relate?</em></p>
</blockquote></th>
<th><blockquote>
<p>Comparar el</p>
<p>consumo de energía, el tiempo de</p>
<p>ejecución y el uso de memoria entre</p>
<p>lenguajes</p>
</blockquote></th>
<th><blockquote>
<p>Medición experimental con problemas del</p>
<p>Computer Language Benchmarks Game en 27 lenguajes</p>
</blockquote></th>
<th><blockquote>
<p>Lenguajes</p>
<p>compilados,</p>
<p>interpretados y de máquina</p>
<p>virtual, entre</p>
<p>ellos Rust</p>
</blockquote></th>
<th><blockquote>
<p>Los lenguajes compilados tienden a ser más eficientes en energía y tiempo; Rust figura entre los más</p>
<p>eficientes del conjunto</p>
<p>estudiado</p>
</blockquote></th>
<th><blockquote>
<p>Respalda de forma general la expectativa de eficiencia de Rust, pero no la demuestra para una API REST que delega el almacenamiento a CouchDB</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>Qinet al.</p>
</blockquote>
<p>(2020)</p></th>
<th><blockquote>
<p><em>Understanding</em></p>
<p><em>memory and thread safety practices and issues in real-world Rust programs</em></p>
</blockquote></th>
<th><blockquote>
<p>Caracterizar el uso de código unsafe y los errores de</p>
<p>memoria y</p>
</blockquote>
<p>concurrencia en Rust</p></th>
<th><blockquote>
<p>Estudio empírico de proyectos reales de Rust y de errores</p>
<p>publicados en ellos</p>
</blockquote></th>
<th><blockquote>
<p>Rust, unsafe , mecanismos de propiedad y</p>
<p>préstamos</p>
</blockquote></th>
<th><blockquote>
<p>Documenta cómo se usa unsafe y qué clases de errores de memoria y de concurrencia siguen</p>
<p>apareciendo en programas reales</p>
</blockquote></th>
<th><blockquote>
<p>Matiza la justificación de la Fase 1: la seguridad de Rust reduce, pero no elimina, los errores de concurrencia</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><p>Junget al.</p>
<p>(2018)</p></th>
<th><blockquote>
<p><em>RustBelt: Securing the foundations of the Rust</em></p>
<p><em>programming</em></p>
<p><em>language</em></p>
</blockquote></th>
<th><blockquote>
<p>Demostrar</p>
<p>formalmente la</p>
<p>solidez del sistema de tipos de Rust</p>
</blockquote></th>
<th><blockquote>
<p>Modelo formal (λRust) con demostración</p>
<p>mecanizada en Coq, incluyendo bibliotecas que usan unsafe</p>
</blockquote></th>
<th><blockquote>
<p>Rust, lógica de separación, Coq</p>
</blockquote></th>
<th><blockquote>
<p>Prueba la seguridad de un subconjunto representativo del lenguaje y de varias</p>
<p>abstracciones de su</p>
<p>biblioteca estándar</p>
</blockquote></th>
<th><blockquote>
<p>Fundamenta teóricamente la garantía de seguridad de</p>
<p>memoria invocada en la Fase 1</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

> **2.2.3. Aplicaciones web progresivas y arquitecturas offline-first**

<table>
<colgroup>
<col style="width: 7%" />
<col style="width: 9%" />
<col style="width: 15%" />
<col style="width: 21%" />
<col style="width: 10%" />
<col style="width: 17%" />
<col style="width: 17%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Autor y año</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Título</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Objetivo</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Metodología</strong></p>
</blockquote></th>
<th><strong>Tecnologías</strong></th>
<th><blockquote>
<p><strong>Resultados</strong></p>
<p><strong>principales</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Relación con nuestro proyecto</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><p>Biørn Hanse net al.</p>
<p>(2017)</p></th>
<th><blockquote>
<p><em>Progressive</em></p>
<p><em>web apps: The possible web</em></p>
<p><em>native unifier</em></p>
<p><em>for mobile</em></p>
<p><em>development</em></p>
</blockquote></th>
<th><blockquote>
<p>Examinar las PWA como tecnología que podría unificar las</p>
<p>aplicaciones web y las nativas</p>
</blockquote></th>
<th><blockquote>
<p>Presentación de las</p>
<p>características de las PWA y comparación de rendimiento mediante dos aplicaciones multiplataforma y una PWA desarrolladas para el estudio</p>
</blockquote></th>
<th><blockquote>
<p>PWA, service workers,</p>
<p>desarrollo</p>
<p>multiplatafor ma, web</p>
<p>móvil</p>
</blockquote></th>
<th><blockquote>
<p>Plantea a las PWA como posible tecnología</p>
<p>unificadora y analiza su rendimiento frente a enfoques</p>
<p>multiplataforma</p>
</blockquote></th>
<th><blockquote>
<p>Respalda la elección de una PWA como forma de ofrecer un cliente único para dispositivos</p>
<p>móviles y de escritorio</p>
</blockquote></th>
</tr>
<tr class="header">
<th><p>Majchrzaket al.</p>
<p>(2018)</p></th>
<th><blockquote>
<p><em>Progressive</em></p>
<p><em>web apps: The definite</em></p>
<p><em>approach to</em></p>
<p><em>cross-platform development?</em></p>
</blockquote></th>
<th><blockquote>
<p>Analizar los</p>
<p>fundamentos de las PWA en el desarrollo multiplataforma y su estado de la técnica</p>
</blockquote></th>
<th><blockquote>
<p>Análisis conceptual y revisión de las posibilidades</p>
<p>tecnológicas de las PWA</p>
</blockquote></th>
<th><blockquote>
<p>PWA,</p>
<p>desarrollo</p>
<p>multiplatafor ma,</p>
<p>aplicaciones web</p>
</blockquote></th>
<th><blockquote>
<p>Sostiene que las PWA pueden ser un paso</p>
<p>hacia un enfoque</p>
<p>unificado de desarrollo, sin presentarlas como solución definitiva</p>
</blockquote></th>
<th><blockquote>
<p>Complementa el</p>
<p>respaldo a la PWA y</p>
<p>recuerda que sus</p>
<p>capacidades dependen de la plataforma y del navegador</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

6 / 15

<table>
<colgroup>
<col style="width: 7%" />
<col style="width: 10%" />
<col style="width: 15%" />
<col style="width: 21%" />
<col style="width: 10%" />
<col style="width: 17%" />
<col style="width: 17%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Autor y año</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Título</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Objetivo</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Metodología</strong></p>
</blockquote></th>
<th><strong>Tecnologías</strong></th>
<th><blockquote>
<p><strong>Resultados</strong></p>
<p><strong>principales</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Relación con nuestro proyecto</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><p>Klepp</p>
<p>mann</p>
<p>et al.</p>
<p>(2019)</p></th>
<th><blockquote>
<p><em>Local-first</em></p>
<p><em>software: You own your data, in spite of the cloud</em></p>
</blockquote></th>
<th><blockquote>
<p>Proponer ideales de diseño para</p>
<p>aplicaciones que</p>
<p>conservan los datos en el dispositivo del usuario y colaboran</p>
</blockquote></th>
<th><blockquote>
<p>Ensayo de diseño; contrasta enfoques existentes con siete ideales y presenta prototipos</p>
</blockquote></th>
<th><blockquote>
<p>CRDT,</p>
<p>almacenami ento local,</p>
<p>sincronizació n entre</p>
<p>dispositivos</p>
</blockquote></th>
<th><blockquote>
<p>Muestra que ninguna de las tecnologías</p>
<p>analizadas cumple</p>
<p>simultáneamente todos los ideales y expone los retos pendientes</p>
</blockquote></th>
<th><blockquote>
<p>Es el principal referente teórico del enfoque</p>
<p>offline-first/local-first: conservar los datos en el dispositivo y</p>
<p>sincronizar después</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

> **2.2.4. Idempotencia, reintentos y control de concurrencia**

<table>
<colgroup>
<col style="width: 7%" />
<col style="width: 8%" />
<col style="width: 15%" />
<col style="width: 18%" />
<col style="width: 12%" />
<col style="width: 21%" />
<col style="width: 16%" />
</colgroup>
<thead>
<tr class="header">
<th><p><strong>Autor</strong></p>
<p><strong>y año</strong></p></th>
<th><blockquote>
<p><strong>Título</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Objetivo</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Metodología</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Tecnologías</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Resultados principales</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Relación con nuestro proyecto</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><p>Helland</p>
<p>(2012)</p></th>
<th><blockquote>
<p><em>Idempotenc e is not a</em></p>
<p><em>medical</em></p>
<p><em>condition</em></p>
</blockquote></th>
<th><blockquote>
<p>Explicar por qué los</p>
<p>mensajes pueden</p>
<p>reintentarse y cómo diseñar sistemas que toleren la repetición</p>
</blockquote></th>
<th><blockquote>
<p>Artículo de práctica; análisis de la mensajería entre servicios y de la</p>
<p>ambigüedad cuando no se recibe confirmación</p>
</blockquote></th>
<th><blockquote>
<p>Mensajería entre servicios,</p>
<p>identificadores de operación,</p>
<p>idempotencia</p>
</blockquote></th>
<th><blockquote>
<p>Sostiene que, como los</p>
<p>mensajes pueden perderse o repetirse, el receptor debe poder procesar duplicados sin repetir sus efectos</p>
</blockquote></th>
<th><blockquote>
<p>Fundamenta que un reintento tras una</p>
<p>respuesta perdida no debe generar una</p>
<p>segunda reserva</p>
</blockquote></th>
</tr>
<tr class="header">
<th><p>Kung</p>
<blockquote>
<p>y</p>
<p>Robins on</p>
</blockquote>
<p>(1981)</p></th>
<th><blockquote>
<p><em>On</em></p>
<p><em>optimistic</em></p>
<p><em>methods for concurrenc y control</em></p>
</blockquote></th>
<th><blockquote>
<p>Proponer métodos de control de concurrencia que no recurren a</p>
<p>bloqueos</p>
</blockquote></th>
<th><blockquote>
<p>Diseño y análisis de</p>
<p>métodos con fases de</p>
<p>lectura, validación y</p>
<p>escritura</p>
</blockquote></th>
<th><blockquote>
<p>Control de</p>
<p>concurrencia</p>
<p>optimista en</p>
<p>bases de datos</p>
</blockquote></th>
<th><blockquote>
<p>Presenta el enfoque optimista, útil cuando se espera que los conflictos sean poco</p>
<p>frecuentes, y lo contrasta con el bloqueo</p>
</blockquote></th>
<th><blockquote>
<p>Marco teórico del</p>
<p>control de versiones mediante revisiones que expone CouchDB</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

> **2.2.6. Fundamentos técnicos de la arquitectura vigente**
>
> Esta subsección explica, con base en estándares y documentación técnica oficial, el funcionamiento de cada tecnología y la razón de su uso. Se trata de fuentes que **describen el comportamiento de las tecnologías**; no son estudios empíricos ni sustentan afirmaciones de rendimiento.
>
> **Aplicación web progresiva (PWA) con TypeScript y Vite.** Una PWA es una aplicación web que incorpora capacidades propias de las aplicaciones instalables, entre ellas el funcionamiento con conectividad limitada, apoyándose en tecnologías estándar de la web como los *service workers* y el manifiesto de la aplicación (Mozilla Developer Network \[MDN\], s. f.-a). Un *service worker* actúa como intermediario entre la aplicación, el navegador y la red, y requiere un contexto seguro (World Wide Web Consortium \[W3C\], s. f.-b). La literatura académica analiza a las PWA principalmente como alternativa para el desarrollo multiplataforma (Biørn-Hansen et al., 2017; Majchrzak et al., 2018). TypeScript añade tipado estático a JavaScript y se compila a código que ejecuta el navegador (Microsoft, s. f.); Vite es una herramienta de desarrollo y empaquetado para aplicaciones web (Vite, s. f.). Por ello, en este proyecto el código del cliente se ejecuta en el navegador y Node.js interviene solo como entorno de las herramientas de compilación.
>
> **Almacenamiento local con IndexedDB.** IndexedDB es una API estándar del navegador para almacenar de forma persistente grandes cantidades de datos estructurados mediante una base de datos transaccional de objetos, con operaciones asíncronas (W3C, s. f.-a; MDN, s. f.-b). Esto permite conservar en el dispositivo las operaciones que el usuario realiza sin conexión, en línea con el principio de mantener los datos en el dispositivo y sincronizar después (Kleppmann et al., 2019). Sus límites son relevantes para el diseño: el almacenamiento está sujeto a cuotas y criterios de desalojo que dependen del navegador (MDN, s. f.-c), y IndexedDB no cifra por sí mismo el contenido que almacena.
>
> **Cola de solicitudes pendientes e idempotencia.** Cuando una solicitud no recibe respuesta, el cliente no puede saber si el servidor la procesó o no; esta es la ambigüedad que la especificación de HTTP reconoce al permitir el reintento automático de métodos idempotentes y que no cubre al método POST (Fielding et al., 2022). Helland (2012) sostiene que, como los mensajes pueden repetirse, el receptor debe diseñarse para tolerar duplicados. Una práctica difundida en servicios web consiste en que el cliente envíe una clave única por operación para que el servidor reconozca los reintentos y no repita sus efectos (Stripe, s. f.). El sistema documentado aplica este enfoque de forma general: las solicitudes pendientes se envían por HTTP y se identifican mediante claves de idempotencia para evitar duplicados. **La fuente de Stripe es documentación de una práctica industrial, no evidencia académica**, y se cita solo para ilustrar el patrón.
>
> **API REST.** REST es un estilo arquitectónico definido por restricciones como cliente-servidor, ausencia de estado entre solicitudes, interfaz uniforme y sistema en capas (Fielding, 2000). La ausencia de estado en el servidor facilita reintentar una solicitud completa cuando la conexión falla, y la interfaz uniforme permite que el cliente PWA y el backend evolucionen de forma independiente, como plantea la independencia funcional de la Fase 1 (sección 4.4).
>
> **Control de concurrencia optimista.** Kung y Robinson (1981) describen los métodos optimistas, que permiten ejecutar operaciones sin bloquear y validan los conflictos al momento de confirmar, de modo que resultan adecuados cuando los conflictos son poco frecuentes. CouchDB aplica una forma de este enfoque: cada documento tiene un identificador ( \_id ) y una revisión ( \_rev ), y una modificación debe indicar la revisión vigente; si otra escritura cambió el documento, CouchDB rechaza la operación con un conflicto de versión (HTTP 409) (Apache CouchDB, s. f.-a). En consecuencia, dos escrituras concurrentes no se sobrescriben en silencio. Este documento describe la propiedad de la base de datos como fundamento teórico; **el modo concreto en que el código del backend la utiliza debe confirmarse en el repositorio** (véase la sección 2.2.8).
>
> **Rust y Axum.** Rust garantiza seguridad de memoria y ausencia de carreras de datos en código seguro mediante su sistema de propiedad y préstamos, sin recolector de basura (Klabnik y Nichols, s. f.), con fundamentos formales (Jung et al., 2018) y limitaciones documentadas en la práctica (Qin et al., 2020). La ausencia de carreras de datos en memoria no equivale a integridad de las reservas: esta depende además de controles en la lógica de negocio y en la base de datos, como ya advierte la Fase 1 (sección 5.2). Axum es un marco para servicios web en Rust construido sobre Tokio y Tower (Axum, s. f.); Tokio es un entorno de ejecución asíncrono para Rust que permite atender muchas conexiones de entrada y salida con un número reducido de hilos (Tokio, s. f.). Este modelo se vincula con el problema de agotamiento de hilos descrito en la Fase 1 (sección 1.2.2.3), aunque su efecto en este sistema es una hipótesis a medir y no un resultado.
>
> **Apache CouchDB.** CouchDB es una base de datos documental que almacena documentos JSON y expone una API HTTP (Apache CouchDB, s. f.-b). Usa control de versiones multiversión mediante revisiones, sin bloqueos de lectura, y se describe como un sistema de consistencia eventual en su configuración distribuida (Apache CouchDB, s. f.-c; Vogels, 2009). Su protocolo de replicación permite sincronizar bases de datos entre instancias y puede generar revisiones en conflicto que deben resolverse (Apache CouchDB, s. f.-d, s. f.-e). Su esquema flexible permite almacenar documentos de distinta forma, como cabañas, recorridos y paquetes. El sistema vigente accede a CouchDB mediante la API HTTP desde el backend en Rust; el protocolo de replicación no se utiliza para sincronizar el navegador con el servidor.
>
> **2.2.7. Documentación técnica oficial utilizada como complemento**

<table>
<colgroup>
<col style="width: 17%" />
<col style="width: 36%" />
<col style="width: 46%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Fuente</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Aporte</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Uso en el proyecto</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Apache CouchDB (s. f.-b), <em>Introduction to the HTTP API</em></p>
</blockquote></th>
<th><blockquote>
<p>Describe la interfaz HTTP/JSON de la base de datos</p>
</blockquote></th>
<th><blockquote>
<p>Sustenta la comunicación entre el backend en Rust y CouchDB</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>Apache CouchDB (s. f.-c), <em>Eventual consistency</em></p>
</blockquote></th>
<th><blockquote>
<p>Explica el modelo de consistencia de CouchDB</p>
</blockquote></th>
<th><blockquote>
<p>Marco conceptual de la consistencia de los datos</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Apache CouchDB (s. f.-d), <em>Replication protocol</em></p>
</blockquote></th>
<th><blockquote>
<p>Describe el protocolo de replicación: comparación de revisiones, transferencia de documentos faltantes y manejo de conflictos</p>
</blockquote></th>
<th><blockquote>
<p>Referencia conceptual; el protocolo no se emplea entre el navegador y el servidor</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>Apache CouchDB (s. f.-e), <em>Replication and conflict model</em></p>
</blockquote></th>
<th><blockquote>
<p>Explica cómo se producen y resuelven los conflictos de revisión</p>
</blockquote></th>
<th><blockquote>
<p>Referencia conceptual de las alternativas no adoptadas</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>MDN (s. f.-a, s. f.-b, s. f.-c) y W3C (s. f.-a, s. f.-b)</p>
</blockquote></th>
<th><blockquote>
<p>Describen las PWA, IndexedDB, las cuotas de almacenamiento y los <em>service workers</em></p>
</blockquote></th>
<th><blockquote>
<p>Fundamento del cliente web y del almacenamiento local</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>MDN (2024), <em>Background Synchronization API</em></p>
</blockquote></th>
<th><blockquote>
<p>Define una API de sincronización en segundo plano y su disponibilidad por navegador, con soporte limitado</p>
</blockquote></th>
<th><blockquote>
<p>Referencia de una alternativa disponible; <strong>no se afirma que el sistema la utilice</strong>, pues el envío de pendientes se describe como una cola HTTP con idempotencia</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Fielding et al. (2022), <em>HTTP Semantics</em> (RFC 9110)</p>
</blockquote></th>
<th><blockquote>
<p>Define la semántica de los métodos HTTP, incluidos los idempotentes, y los códigos de respuesta</p>
</blockquote></th>
<th><blockquote>
<p>Fundamento del reintento y del manejo de conflictos</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>Axum (s. f.) y Tokio (s. f.)</p>
</blockquote></th>
<th><blockquote>
<p>Describen el marco web y el entorno asíncrono utilizados en el backend</p>
</blockquote></th>
<th><blockquote>
<p>Descripción de la tecnología del backend</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Vite (s. f.) y Microsoft (s. f.)</p>
</blockquote></th>
<th>Describen la herramienta de construcción y el lenguaje del cliente</th>
<th><blockquote>
<p>Descripción de la tecnología del cliente</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>Stripe (s. f.), <em>Idempotent requests</em></p>
</blockquote></th>
<th><blockquote>
<p>Documenta una práctica industrial de claves de idempotencia</p>
</blockquote></th>
<th><blockquote>
<p>Ilustración del patrón; no es evidencia académica</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

> **2.2.8. Correspondencia entre la fundamentación y el sistema**
>
> La siguiente tabla distingue lo que el sistema documentado utiliza de lo que se conserva solo como referencia conceptual, con el fin de no presentar como funcionalidad implementada algo que no lo esté.

<table>
<colgroup>
<col style="width: 46%" />
<col style="width: 53%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Elemento</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Fundamentación</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Control de concurrencia optimista ( _rev , HTTP 409)</p>
</blockquote></th>
<th><blockquote>
<p>Kung y Robinson (1981); Apache CouchDB (s. f.- a)</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>Replicación de CouchDB entre navegador y servidor</p>
</blockquote></th>
<th><blockquote>
<p>Apache CouchDB (s. f.-d)</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Background Synchronization API</p>
</blockquote></th>
<th><blockquote>
<p>MDN (2024)</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>CRDT</p>
</blockquote></th>
<th><blockquote>
<p>Shapiro et al. (2011); Kleppmann y Beresford (2017)</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

<table>
<colgroup>
<col style="width: 46%" />
<col style="width: 53%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Elemento</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Fundamentación</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>PWA con TypeScript y Vite</p>
</blockquote></th>
<th><blockquote>
<p>Biørn-Hansen et al. (2017); Majchrzak et al. (2018); MDN (s. f.-a)</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>Almacenamiento local en IndexedDB</p>
</blockquote></th>
<th><blockquote>
<p>W3C (s. f.-a); MDN (s. f.-b); Kleppmann et al. (2019)</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Cola HTTP de solicitudes pendientes con idempotencia</p>
</blockquote></th>
<th><blockquote>
<p>Helland (2012); Fielding et al. (2022)</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>API REST en Rust con Axum</p>
</blockquote></th>
<th><blockquote>
<p>Fielding (2000); Axum (s. f.); Tokio (s. f.)</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Apache CouchDB como base de datos</p>
</blockquote></th>
<th><blockquote>
<p>Apache CouchDB (s. f.-a, s. f.-b)</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

> **2.2.9. Síntesis de la matriz**
>
> 1\. **Hay buena base conceptual** sobre bases NoSQL, consistencia eventual, control de concurrencia optimista, idempotencia y offline-first (Cattell, 2011; DeCandia et al., 2007; Abadi, 2012; Vogels, 2009; Kung y Robinson, 1981; Helland, 2012; Kleppmann et al., 2019).
>
> 2\. **La literatura académica sobre PWA localizada** se centra en el desarrollo multiplataforma (Biørn-Hansen et al., 2017; Majchrzak et al., 2018), no en la resiliencia ante conectividad intermitente ni en sistemas de reservas.
>
> 3\. **La evidencia arbitrada sobre Rust** que se localizó se refiere a eficiencia en programas de referencia, seguridad de memoria y corrección formal (Pereira et al., 2017; Qin et al., 2020; Jung et al., 2018), no a servicios web conectados con bases documentales.
>
> 4\. **Las fuentes sobre idempotencia** son conceptuales o de práctica industrial (Helland, 2012; Stripe, s. f.); no se localizaron mediciones de su efecto en una PWA con conectividad degradada.

5\. **Ninguna de las fuentes seleccionadas combina** Rust, CouchDB y una PWA con persistencia local y cola de solicitudes en una misma evaluación.

> **2.3. Identificación de la brecha de investigación**
>
> **2.3.1. Lo que demuestran las investigaciones consultadas**

<table>
<colgroup>
<col style="width: 15%" />
<col style="width: 55%" />
<col style="width: 28%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Aspecto</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Qué respalda la literatura</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Fuentes</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Consistencia eventual y disponibilidad</p>
</blockquote></th>
<th><blockquote>
<p>Es un compromiso de diseño legítimo y estudiado en sistemas replicados; existen compromisos entre latencia y consistencia incluso sin particiones</p>
</blockquote></th>
<th>DeCandia et al. (2007); Abadi (2012); Vogels (2009)</th>
</tr>
<tr class="header">
<th><blockquote>
<p>Modelos de datos NoSQL</p>
</blockquote></th>
<th><blockquote>
<p>Los almacenes documentales son una categoría reconocida, con distintos mecanismos de replicación y consistencia</p>
</blockquote></th>
<th><blockquote>
<p>Cattell (2011)</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>PWA</p>
</blockquote></th>
<th><blockquote>
<p>Son una alternativa de desarrollo multiplataforma basada en estándares web, con capacidades que dependen del navegador</p>
</blockquote></th>
<th><blockquote>
<p>Biørn-Hansen et al. (2017); Majchrzak et al. (2018)</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>Offline-first/local-first</p>
</blockquote></th>
<th><blockquote>
<p>Mantener datos en el dispositivo y sincronizar después es un enfoque deseable, pero ninguna tecnología cubre todos los ideales y persisten retos</p>
</blockquote></th>
<th><blockquote>
<p>Kleppmann et al. (2019)</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Idempotencia</p>
</blockquote></th>
<th><blockquote>
<p>Es un requisito para tolerar mensajes repetidos en sistemas distribuidos</p>
</blockquote></th>
<th><blockquote>
<p>Helland (2012)</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

11 / 15

<table>
<colgroup>
<col style="width: 15%" />
<col style="width: 55%" />
<col style="width: 28%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Aspecto</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Qué respalda la literatura</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Fuentes</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Concurrencia optimista</p>
</blockquote></th>
<th><blockquote>
<p>Es un método de control de concurrencia sin bloqueos, adecuado cuando los conflictos son poco frecuentes</p>
</blockquote></th>
<th><blockquote>
<p>Kung y Robinson (1981)</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>Replicación con revisiones y conflictos</p>
</blockquote></th>
<th><blockquote>
<p>El enfoque MVCC con árboles de revisión de CouchDB ha servido de base para otros trabajos, y existen alternativas basadas en CRDT</p>
</blockquote></th>
<th><blockquote>
<p>Brocco et al. (2020); Shapiro et al. (2011); Kleppmann y Beresford (2017)</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Eficiencia de Rust</p>
</blockquote></th>
<th><blockquote>
<p>En programas de referencia, Rust se ubica entre los lenguajes más eficientes en energía y tiempo</p>
</blockquote></th>
<th><blockquote>
<p>Pereira et al. (2017)</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>Seguridad de Rust</p>
</blockquote></th>
<th><blockquote>
<p>Su sistema de tipos tiene fundamentos formales; aun así, unsafe y la concurrencia siguen produciendo errores en programas reales</p>
</blockquote></th>
<th><blockquote>
<p>Jung et al. (2018); Qin et al. (2020)</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

> **2.3.2. Aspectos no suficientemente estudiados en los antecedentes**
>
> A partir de las fuentes seleccionadas (y sujeto a lo que arroje la búsqueda completa propuesta en la sección 2.1), se identifican las siguientes carencias:
>
> 1\. **Rendimiento operativo de un backend Rust frente a CouchDB.** Los estudios de eficiencia de Rust usan programas de cómputo (Pereira et al., 2017) y no cargas de un servicio REST que delega el almacenamiento a una base documental por HTTP. No se encontró en las fuentes arbitradas revisadas una medición de throughput y latencia de esa configuración.
>
> 2\. **Consumo de recursos de la combinación completa.** Brocco et al. (2020) reportan memoria y tiempo para una biblioteca de replicación, pero no para un backend con CouchDB. Falta información sobre CPU y RAM de un servidor Rust con CouchDB bajo carga.
>
> 3\. **Cola de solicitudes con idempotencia bajo red degradada.** La literatura sobre idempotencia y reintentos es conceptual o de práctica industrial (Helland, 2012; Stripe, s. f.), y la de PWA se centra en el desarrollo multiplataforma (Biørn-Hansen et al., 2017; Majchrzak et al., 2018). No se localizaron mediciones reproducibles de latencia de recuperación, duplicados evitados y tasa de errores de una PWA que reenvía operaciones pendientes con latencia, pérdida de paquetes y ancho de banda limitados.
>
> 4\. **Comparación contra un backend monolítico tradicional en iguales condiciones.** Las fuentes seleccionadas no ofrecen una comparación controlada de este tipo con las mismas cargas, volumen de datos e infraestructura.
>
> 5\. **Aplicación a sistemas de gestión de micronegocios.** Los antecedentes tratan de sistemas genéricos o de colaboración; no se encontraron estudios arbitrados que evalúen estas tecnologías en reservas para micronegocios turísticos rurales.
>
> 6\. **Reservas concurrentes sobre un recurso finito.** La Fase 1 reconoce que la seguridad de Rust no evita por sí sola la duplicación de reservas. Los antecedentes sobre control optimista (Kung y Robinson, 1981) y consistencia eventual muestran el compromiso general, pero no cómo diseñar y medir la integridad de cupos sobre CouchDB con clientes que envían operaciones tras una desconexión.
>
> **2.3.3. Oportunidad de investigación y pertinencia del proyecto**
>
> Lo que sigue **no está demostrado por la literatura consultada**; constituye la oportunidad que el proyecto se propone explorar:
>
> **Oportunidad 1.** Medir, en un entorno Docker reproducible, el throughput, la latencia y el consumo de RAM y CPU de un backend Rust con Axum que interactúa con Apache CouchDB, frente a un backend monolítico de referencia.
>
> **Oportunidad 2.** Cuantificar la latencia de recuperación y la tasa de errores del reenvío de solicitudes pendientes bajo conectividad limitada, pérdida de paquetes e interrupciones temporales, con una PWA que conserva las operaciones en IndexedDB.

12 / 15

> **Oportunidad 3.** Registrar los rechazos por conflicto de versión y los reintentos con idempotencia como parte de las métricas, evaluando si se evitan las reservas duplicadas.
>
> **Oportunidad 4.** Aportar un caso contextualizado en el ecoturismo rural salvadoreño, cuya bibliografía técnica es escasa.
>
> **Pertinencia.** El proyecto no pretende introducir una tecnología nueva ni demostrar que nadie haya estudiado estas piezas por separado, afirmación que la búsqueda en cuatro bases no podría sostener de forma absoluta. Su aporte es **comparativo y contextual**: producir evidencia medida y reproducible sobre una combinación de tecnologías cuya evaluación conjunta no se encontró en las fuentes revisadas.
>
> **Referencias**
>
> Abadi, D. (2012). Consistency tradeoffs in modern distributed database system design: CAP is only part of the story. *Computer, 45*(2), 37–42. <u>https://doi.org/10.1109/MC.2012.33</u>
>
> Apache CouchDB. (s. f.-a). *Documents*. Apache Software Foundation. <u>https://docs.couchdb.org/en/stable/api/document/common.html</u> Apache CouchDB. (s. f.-b). *Introduction to the HTTP API*. Apache Software Foundation. <u>https://docs.couchdb.org/en/stable/intro/api.html</u> Apache CouchDB. (s. f.-c). *Eventual consistency*. Apache Software Foundation. <u>https://docs.couchdb.org/en/stable/intro/consistency.html</u> Apache CouchDB. (s. f.-d). *Replication protocol*. Apache Software Foundation. <u>https://docs.couchdb.org/en/stable/replication/protocol.html</u> Apache CouchDB. (s. f.-e). *Replication and conflict model*. Apache Software Foundation. <u>https://docs.couchdb.org/en/stable/replication/conflicts.html</u>

13 / 15

Axum. (s. f.). *axum: Web application framework that focuses on ergonomics and modularity*. docs.rs. <u>https://docs.rs/axum/latest/axum/</u>

Biørn-Hansen, A., Majchrzak, T. A., y Grønli, T.-M. (2017). Progressive web apps: The possible web-native unifier for mobile development. En *Proceedings of the 13th International Conference on Web Information Systems and Technologies (WEBIST 2017)* (pp. 344–351). SciTePress.

<u>https://doi.org/10.5220/0006353703440351</u>

Brocco, A., Ceppi, P., y Sinigaglia, L. (2020). libJoTS: JSON that syncs!? En *Proceedings of the 28th Italian Symposium on Advanced Database Systems (SEBD 2020)* (CEUR Workshop Proceedings, Vol. 2646). <u>https://ceur-ws.org/Vol-2646/06-paper.pdf</u>

Cattell, R. (2011). Scalable SQL and NoSQL data stores. *ACM SIGMOD Record, 39*(4), 12–27.

DeCandia, G., Hastorun, D., Jampani, M., Kakulapati, G., Lakshman, A., Pilchin, A., Sivasubramanian, S., Vosshall, P., y Vogels, W. (2007). Dynamo: Amazon's highly available key-value store. En *Proceedings of the 21st ACM Symposium on Operating Systems Principles (SOSP '07)* (pp. 205–220). ACM. <u>https://doi.org/10.1145/1294261.1294281</u>

Fielding, R. T. (2000). *Architectural styles and the design of network-based software architectures* \[Tesis doctoral, University of California, Irvine\]. <u>https://ics.uci.edu/~fielding/pubs/dissertation/top.htm</u>

Fielding, R. T., Nottingham, M., y Reschke, J. (Eds.). (2022). *HTTP semantics* (RFC 9110). Internet Engineering Task Force. <u>https://www.rfc-editor.org/info/rfc9110</u> Helland, P. (2012). Idempotence is not a medical condition. *ACM Queue, 10*(4), 30–46. <u>https://doi.org/10.1145/2181796.2187821</u>

Jung, R., Jourdan, J.-H., Krebbers, R., y Dreyer, D. (2018). RustBelt: Securing the foundations of the Rust programming language. *Proceedings of the ACM on Programming Languages, 2*(POPL), Artículo 66. <u>https://doi.org/10.1145/3158154</u>

Klabnik, S., y Nichols, C. (s. f.). *The Rust programming language*. <u>https://doc.rust-lang.org/book/</u>

Kleppmann, M., y Beresford, A. R. (2017). A conflict-free replicated JSON datatype. *IEEE Transactions on Parallel and Distributed Systems, 28*(10), 2733–2746. <u>https://doi.org/10.1109/TPDS.2017.2697382</u>

Kleppmann, M., Wiggins, A., van Hardenberg, P., y McGranaghan, M. (2019). Local-first software: You own your data, in spite of the cloud. En *Proceedings of the 2019 ACM SIGPLAN International Symposium on New Ideas, New Paradigms, and Reflections on Programming and Software (Onward! 2019)* (pp. 154–178). ACM. <u>https://doi.org/10.1145/3359591.3359737</u>

Kung, H. T., y Robinson, J. T. (1981). On optimistic methods for concurrency control. *ACM Transactions on Database Systems, 6*(2), 213–226. <u>https://doi.org/10.1145/319566.319567</u>

Majchrzak, T. A., Biørn-Hansen, A., y Grønli, T.-M. (2018). Progressive web apps: The definite approach to cross-platform development? En *Proceedings of the 51st Hawaii International Conference on System Sciences (HICSS 2018)*. <u>https://doi.org/10.24251/HICSS.2018.718</u>

Microsoft. (s. f.). *TypeScript documentation*. <u>https://www.typescriptlang.org/docs/</u>

Mozilla Developer Network. (s. f.-a). *Progressive web apps*. MDN Web Docs. <u>https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps</u> 14 / 15

> Mozilla Developer Network. (s. f.-b). *IndexedDB API*. MDN Web Docs. <u>https://developer.mozilla.org/en-US/docs/Web/API/IndexedDB_API</u>
>
> Mozilla Developer Network. (s. f.-c). *Storage quotas and eviction criteria*. MDN Web Docs. <u>https://developer.mozilla.org/en US/docs/Web/API/Storage_API/Storage_quotas_and_eviction_criteria</u>
>
> Mozilla Developer Network. (2024). *Background Synchronization API*. MDN Web Docs. <u>https://developer.mozilla.org/en US/docs/Web/API/Background_Synchronization_API</u>
>
> Pereira, R., Couto, M., Ribeiro, F., Rua, R., Cunha, J., Fernandes, J. P., y Saraiva, J. (2017). Energy efficiency across programming languages: How do energy, time, and memory relate? En *Proceedings of the 10th ACM SIGPLAN International Conference on Software Language Engineering (SLE 2017)* (pp. 256–267). ACM. <u>https://doi.org/10.1145/3136014.3136031</u>
>
> Qin, B., Chen, Y., Yu, Z., Song, L., y Zhang, Y. (2020). Understanding memory and thread safety practices and issues in real-world Rust programs. En *Proceedings of the 41st ACM SIGPLAN Conference on Programming Language Design and Implementation (PLDI 2020)* (pp. 763–779). ACM. <u>https://doi.org/10.1145/3385412.3386036</u>
>
> Shapiro, M., Preguiça, N., Baquero, C., y Zawirski, M. (2011). Conflict-free replicated data types. En X. Défago, F. Petit, y V. Villain (Eds.), *Stabilization, Safety, and Security of Distributed Systems (SSS 2011)* (Lecture Notes in Computer Science, Vol. 6976, pp. 386–400). Springer. <u>https://doi.org/10.1007/978-3-642-</u> <u>24550-3_29</u>
>
> Stripe. (s. f.). *Idempotent requests*. Stripe API Reference. <u>https://docs.stripe.com/api/idempotent_requests</u>
>
> Tokio. (s. f.). *Tokio: An asynchronous Rust runtime*. <u>https://tokio.rs/</u>
>
> Vite. (s. f.). *Getting started*. <u>https://vite.dev/guide/</u>
>
> Vogels, W. (2009). Eventually consistent. *Communications of the ACM, 52*(1), 40–44. <u>https://doi.org/10.1145/1435417.1435432</u> World Wide Web Consortium. (s. f.-a). *Indexed Database API 3.0*. W3C. <u>https://www.w3.org/TR/IndexedDB/</u>
>
> World Wide Web Consortium. (s. f.-b). *Service workers*. W3C. <u>https://www.w3.org/TR/service-workers/</u>
