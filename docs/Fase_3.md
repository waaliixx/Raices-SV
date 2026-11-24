> **Fase 3: Diseño Metodológico y Experimental**
>
> **Proyecto:** Raíces SV: plataforma de reservas y experiencias para micronegocios de ecoturismo local **Asignatura:** Bases de Datos II · Universidad de El Salvador, Facultad Multidisciplinaria de Occidente **Sistema evaluado (implementación existente):** PWA en TypeScript y Vite · IndexedDB · cola HTTP secuencial de solicitudes pendientes con claves de idempotencia · API REST en Rust con Axum · Apache CouchDB con control de concurrencia optimista por revisiones
>
> **3.1. Pregunta, hipótesis y variables**
>
> **3.1.1. Pregunta de investigación y supuesto general**
>
> **Pregunta.** ¿En qué medida el sistema Raíces SV (PWA con cola idempotente en IndexedDB, API en Rust con Axum y Apache CouchDB) cumple, en condiciones de laboratorio con carga concurrente e interrupciones de conexión simuladas, las metas de rendimiento, integridad y recuperación planteadas en la Fase 1?
>
> **Supuesto general.** El sistema cumple esas metas en las condiciones evaluadas. Se descompone en las hipótesis de la sección 3.1.4, que se contrastan una por una; no se emite un veredicto único.
>
> **3.1.2. Sistema evaluado**
>
> Un único sistema, sin comparación. Se evalúan dos niveles:
>
> **Servidor** (API Rust + CouchDB): pruebas HTTP directas contra la API.
>
> **Cliente + servidor** (PWA real en un navegador): pruebas de la cola, la persistencia local y el reenvío.
>
> **Interpretación.** Las diferencias entre condiciones (cargas, perfiles de red) describen el comportamiento del sistema. No se atribuyen a Rust, a CouchDB ni a otro componente por separado, porque el diseño no los aísla.
>
> **3.1.3. Variables**

<table>
<colgroup>
<col style="width: 10%" />
<col style="width: 22%" />
<col style="width: 67%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Tipo</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Variable</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Niveles / definición</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><strong>Independientes</strong></th>
<th><blockquote>
<p>Nivel de carga concurrente</p>
</blockquote></th>
<th><blockquote>
<p>L1, L2, L3 (clientes virtuales; provisional 5, 20 y 50). L2 es la <strong>carga de referencia</strong> para evaluar las metas</p>
</blockquote></th>
</tr>
<tr class="header">
<th></th>
<th><blockquote>
<p>Concurrencia sobre un mismo cupo</p>
</blockquote></th>
<th><blockquote>
<p>C1, C2, C3 (provisional 5, 20 y 50 clientes simultáneos)</p>
</blockquote></th>
</tr>
<tr class="odd">
<th></th>
<th><blockquote>
<p>Perfil de red durante la recuperación</p>
</blockquote></th>
<th><blockquote>
<p>R0 estable · R1 latencia 200 ms · R2 latencia 500 ms con 256 kbit/s (provisional)</p>
</blockquote></th>
</tr>
<tr class="header">
<th></th>
<th><blockquote>
<p>Modo de corte</p>
</blockquote></th>
<th><blockquote>
<p>A: navegador sin conexión (genera eventos) · B: corte silencioso (exploratorio)</p>
</blockquote></th>
</tr>
<tr class="odd">
<th></th>
<th><blockquote>
<p>Tamaño del lote pendiente</p>
</blockquote></th>
<th><blockquote>
<p>B1 = 40, B2 = 100 solicitudes (provisional)</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

3 / 15

<table>
<colgroup>
<col style="width: 10%" />
<col style="width: 22%" />
<col style="width: 67%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Tipo</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Variable</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Niveles / definición</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th></th>
<th><blockquote>
<p>Tipo de duplicado</p>
</blockquote></th>
<th><blockquote>
<p>repetición secuencial · envío concurrente · respuesta perdida</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p><strong>Dependientes</strong></p>
</blockquote></th>
<th><blockquote>
<p>Rendimiento <em>T</em></p>
</blockquote></th>
<th><blockquote>
<p>Reservas exitosas por segundo</p>
</blockquote></th>
</tr>
<tr class="odd">
<th></th>
<th><blockquote>
<p>Tiempo de procesamiento</p>
</blockquote></th>
<th><blockquote>
<p>p50, p95 y p99 por operación (catálogo, disponibilidad, reserva)</p>
</blockquote></th>
</tr>
<tr class="header">
<th></th>
<th>Recuperación <em>Ls</em> y velocidad de vaciado</th>
<th><blockquote>
<p><em>Ls = tf − tr</em>; solicitudes procesadas por segundo entre <em>tr</em> y <em>tf</em></p>
</blockquote></th>
</tr>
<tr class="odd">
<th></th>
<th><blockquote>
<p>Éxito y errores de sincronización</p>
</blockquote></th>
<th><blockquote>
<p>Clasificación por solicitud; <em>TE</em></p>
</blockquote></th>
</tr>
<tr class="header">
<th></th>
<th><blockquote>
<p>Integridad</p>
</blockquote></th>
<th><blockquote>
<p>Personas confirmadas frente a capacidad; efectos persistidos por clave</p>
</blockquote></th>
</tr>
<tr class="odd">
<th></th>
<th><blockquote>
<p>Comportamiento de la contención</p>
</blockquote></th>
<th><blockquote>
<p>Proporción de aceptadas, rechazos por cupo y rechazos por contención</p>
</blockquote></th>
</tr>
<tr class="header">
<th></th>
<th><blockquote>
<p>Consumo de recursos</p>
</blockquote></th>
<th><blockquote>
<p>RAM y CPU de api y couchdb</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p><strong>Controladas</strong></p>
</blockquote></th>
<th><blockquote>
<p>Hardware y sistema operativo</p>
</blockquote></th>
<th><blockquote>
<p>Misma máquina, mismo SO y versión de Docker</p>
</blockquote></th>
</tr>
<tr class="header">
<th></th>
<th><blockquote>
<p>Software</p>
</blockquote></th>
<th>Commit fijado; imágenes <strong>construidas una sola vez</strong> y reutilizadas en todas las ejecuciones (sus identificadores se registran)</th>
</tr>
<tr class="odd">
<th></th>
<th><blockquote>
<p>Datos</p>
</blockquote></th>
<th><blockquote>
<p>Sintéticos, con semilla; fechas futuras; estado limpio por ejecución</p>
</blockquote></th>
</tr>
<tr class="header">
<th></th>
<th><blockquote>
<p>Navegador</p>
</blockquote></th>
<th><blockquote>
<p>Chromium, versión fija de Playwright</p>
</blockquote></th>
</tr>
<tr class="odd">
<th></th>
<th><blockquote>
<p>Carga del equipo</p>
</blockquote></th>
<th><blockquote>
<p>Sin otras aplicaciones; generador y sistema no compiten (3.2.9)</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

> **3.1.4. Hipótesis operacionalizadas**
>
> Cada hipótesis se evalúa sobre las **ejecuciones** (observaciones independientes). Las metas son las de la Fase 1, sección 4.3.

<table>
<colgroup>
<col style="width: 7%" />
<col style="width: 70%" />
<col style="width: 16%" />
<col style="width: 5%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Código</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Hipótesis (H1)</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>H0</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Escena rios</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p><strong>H-R</strong></p>
<p>Rendimient o</p>
</blockquote></th>
<th><blockquote>
<p>Con red local estable y la carga de referencia L2, el sistema procesa al menos 10 reservas exitosas por segundo y el percentil 95 del tiempo de procesamiento de catálogo, disponibilidad y reserva es menor de 500 ms</p>
</blockquote></th>
<th><blockquote>
<p>No se cumple al menos una de las dos metas</p>
</blockquote></th>
<th><blockquote>
<p>S1, S2</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p><strong>H-I</strong></p>
<p>Integridad</p>
</blockquote></th>
<th><blockquote>
<p>Bajo reservas concurrentes sobre un mismo cupo, el sistema nunca confirma más personas que la capacidad</p>
</blockquote></th>
<th><blockquote>
<p>Existe al menos una</p>
<p>ejecución con sobreventa</p>
</blockquote></th>
<th><blockquote>
<p>S3</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p><strong>H-D</strong></p>
</blockquote>
<p>Duplicados</p></th>
<th><blockquote>
<p>El reenvío de una misma clave de idempotencia (secuencial, concurrente o tras respuesta perdida) produce exactamente un efecto persistido</p>
</blockquote></th>
<th><blockquote>
<p>Existe al menos una clave con más de un efecto</p>
</blockquote></th>
<th><blockquote>
<p>S4</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p><strong>H-C</strong></p>
<p>Recuperaci ón</p>
</blockquote></th>
<th><blockquote>
<p>Tras restablecerse la conexión (modo A, red R0), la cola se vacía sin intervención con una tasa de errores de sincronización menor del 5 % y un lote B1 se procesa en un máximo de 10 s</p>
</blockquote></th>
<th><blockquote>
<p>No se cumple al menos una de las dos metas</p>
</blockquote></th>
<th><blockquote>
<p>S5</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p><strong>H-M</strong></p>
<p>Recursos</p>
</blockquote></th>
<th><blockquote>
<p>El contenedor de la API mantiene un consumo de memoria menor de 512 MB bajo la carga L3</p>
</blockquote></th>
<th><blockquote>
<p>El consumo alcanza o supera 512 MB</p>
</blockquote></th>
<th><blockquote>
<p>S1, S2</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

> **PE1.** ¿Qué ocurre con la cola ante un corte que no cambia el estado de conexión del navegador (modo B)? ¿Qué disparador la reactiva? **PE2.** ¿Cómo crece *Ls* con la latencia (R0, R1, R2) y con el tamaño del lote? ¿Se aproxima a *tamaño del lote × tiempo por solicitud*, como cabe esperar de una cola secuencial?
>
> **PE3.** ¿A partir de qué concurrencia sobre un mismo cupo aparecen rechazos por contención con cupo todavía libre?
>
> **PE4.** ¿Cómo varían *T* y los percentiles al pasar de L1 a L3?
>
> **3.1.5. Criterios de aceptación e interpretación**

<table>
<colgroup>
<col style="width: 7%" />
<col style="width: 22%" />
<col style="width: 70%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Métrica</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Criterio de aceptación</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Resultado posible → interpretación</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p><em>T</em> en L2</p>
</blockquote></th>
<th><blockquote>
<p>Límite inferior del IC 95 % (bootstrap) de la mediana entre ejecuciones ≥ 10 reservas/s</p>
</blockquote></th>
<th><blockquote>
<p>Cumple · <strong>no concluyente</strong> si el IC contiene 10 (se amplía <em>n</em> o se reporta así) · no cumple si el límite superior &lt; 10</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>p95 por</p>
<p>operación</p>
</blockquote></th>
<th><blockquote>
<p>Límite superior del IC 95 % de la media de los p95 por ejecución &lt; 500 ms</p>
</blockquote></th>
<th><blockquote>
<p>Igual lógica, por operación</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Memoria de la API</p>
</blockquote></th>
<th><blockquote>
<p>Máximo por ejecución &lt; 512 MB en todas las ejecuciones de L3</p>
</blockquote></th>
<th><blockquote>
<p>Cumple · si no, se informa la proporción de ejecuciones que lo superan</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p><em>TE</em> en S5</p>
</blockquote>
<p>modo A, R0</p></th>
<th><blockquote>
<p>Límite superior del IC de Wilson (95 %) de la tasa agregada &lt; 5 %</p>
</blockquote></th>
<th><blockquote>
<p>Cumple o no concluyente</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p><em>Ls</em> en S5</p>
</blockquote>
<p>modo A, R0</p></th>
<th><blockquote>
<p>Límite superior del IC 95 % de la media de <em>Ls</em> ≤ 10 s</p>
</blockquote></th>
<th><blockquote>
<p>Cumple o no cumple; con lotes grandes o latencias altas (R1, R2) el incumplimiento es esperable en una cola secuencial y <strong>no constituye un defecto</strong>: se reporta con datos</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>Sobreventa y</p>
<p>duplicados</p>
</blockquote></th>
<th><blockquote>
<p><strong>Cero</strong> violaciones en todas las</p>
<p>ejecuciones</p>
</blockquote></th>
<th><blockquote>
<p>Una sola violación refuta la hipótesis y se reporta como hallazgo con sus datos. Cero violaciones en <em>n</em> ejecuciones <strong>no demuestra</strong> ausencia de fallos: con <em>n</em> = 10 el límite superior del 95 % para la probabilidad de violación por ejecución es de aproximadamente 3/<em>n</em>, es decir, cercano al 30 %</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

> **Reglas generales.** (a) Un resultado desfavorable o no concluyente es un resultado válido y se reporta con el mismo detalle. (b) Las metas de la Fase 1 son metas iniciales, no umbrales derivados de la literatura: no alcanzarlas describe el sistema en estas condiciones, no lo descalifica. (c) No se emite una conclusión global única; cada hipótesis se resuelve por separado. (d) Si una métrica no puede medirse con confiabilidad en el piloto, se retira y se documenta (3.2.7).
>
> **3.2. Diseño experimental y control de variables**
>
> **3.2.1. Tipo de diseño**
>
> Estudio experimental de laboratorio, **descriptivo y de verificación**, sin grupo de comparación. Se usan **bloques de repetición**: cada bloque ejecuta todas las celdas una vez, en orden aleatorio. Las pruebas de carga y de la cola, que dependen de la red emulada, se ejecutan en sesiones separadas para que el generador y el navegador no compitan por el equipo.
>
> **3.2.2. Escenarios y celdas**

<table style="width:100%;">
<colgroup>
<col style="width: 16%" />
<col style="width: 55%" />
<col style="width: 13%" />
<col style="width: 14%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Escenario</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Propósito</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Cliente de prueba</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Celdas</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p><strong>S0. Verificación previa</strong></p>
</blockquote></th>
<th><blockquote>
<p>Confirmar el contrato y los textos de error antes de medir; no entra al análisis</p>
</blockquote></th>
<th><blockquote>
<p>k6 o script</p>
</blockquote></th>
<th><blockquote>
<p>1</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p><strong>S1. Carga de lectura</strong></p>
</blockquote></th>
<th><blockquote>
<p>Tiempo de procesamiento y rendimiento de catálogo y disponibilidad</p>
</blockquote></th>
<th><blockquote>
<p>k6</p>
</blockquote></th>
<th><blockquote>
<p>3 (L1 a L3)</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p><strong>S2. Carga de escritura</strong></p>
</blockquote></th>
<th><blockquote>
<p>Rendimiento y tiempo de procesamiento del registro de reservas en cupos independientes</p>
</blockquote></th>
<th><blockquote>
<p>k6</p>
</blockquote></th>
<th><blockquote>
<p>3 (L1 a L3)</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p><strong>S3. Contención sobre un cupo</strong></p>
</blockquote></th>
<th><blockquote>
<p>Integridad de cupos y comportamiento de la contención</p>
</blockquote></th>
<th><blockquote>
<p>k6</p>
</blockquote></th>
<th><blockquote>
<p>3 (C1 a C3)</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p><strong>S4. Duplicados</strong></p>
</blockquote></th>
<th><blockquote>
<p>Idempotencia: (a) repetición secuencial, (b) envío concurrente de la misma clave, (c) respuesta perdida con la PWA real</p>
</blockquote></th>
<th><blockquote>
<p>k6 (a, b); pwa-driver (c)</p>
</blockquote></th>
<th><blockquote>
<p>3</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p><strong>S5. Cola ante</strong></p>
<p><strong>interrupciones</strong></p>
</blockquote></th>
<th><blockquote>
<p>Persistencia, reenvío, recuperación y errores</p>
</blockquote></th>
<th><blockquote>
<p>pwa-driver (PWA real)</p>
</blockquote></th>
<th><blockquote>
<p>5 de núcleo + 4</p>
<p>extensiones</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

> **Celdas de S5.**
>
> *Núcleo:* **5-1** modo A, R0, B1 · **5-2** modo A, R1, B1 · **5-3** modo A, R2, B1 · **5-4** corte durante el vaciado (R0, B1) · **5-5** lote mixto con rechazos de negocio (R0, B1).
>
> *Extensiones (si el tiempo lo permite):* **5-6** modo A, R0, B2 · **5-7** fallas de solicitud inyectadas con reintento manual simulado · **5-8** modo B, R0, B1 (exploratorio) · **5-9** persistencia tras recarga sin conexión (funcional).
>
> **Núcleo mínimo:** S0 más 17 celdas (3 + 3 + 3 + 3 + 5). Las celdas de las extensiones se ejecutan solo si el piloto muestra que el tiempo alcanza. **3.2.3. Número de repeticiones**
>
> **Piloto:** 3 repeticiones por celda, para depurar los guiones, confirmar los puntos \[PILOTO\] , fijar los parámetros y comprobar que el generador no satura el equipo. Los datos del piloto no se mezclan con los del experimento definitivo.
>
> **Definitivo:** *n* = 10 ejecuciones por celda como valor inicial (*n* = 5 en las celdas exploratorias). No se calcula potencia formal; *n* se fija por factibilidad y se declara. Orden de magnitud de planificación (no es una medición): 17 celdas × 10 repeticiones ≈ 170 ejecuciones de pocos minutos cada una, repartidas en varias sesiones; si el piloto lo muestra inviable, se reduce *n* y se documenta.
>
> Se repite en dos niveles: ejecuciones independientes (arranque limpio) y, dentro de cada una, una ventana de medición con muestreo continuo (Kalibera y Jones, 2013).
>
> **3.2.4. Aleatorización**
>
> Una semilla maestra por bloque, registrada, determina el orden de las celdas del bloque (Fisher-Yates) y deriva las semillas de datos (nombres, correos, personas, fechas). El bloque *k + 1* no comienza hasta terminar el *k*.

6 / 15

> **3.2.5. Control de las condiciones de red**
>
> No se usa tc / netem ni otras herramientas del sistema operativo: se emula la red **en el navegador**, con herramientas externas que no tocan el sistema.
>
> **Modo A (corte con eventos).** context.setOffline(true) y setOffline(false) de Playwright; el navegador emite los eventos offline y online . El instante de restablecer la conexión es *tr*.
>
> **Perfiles R1 y R2.** Emulación de latencia y ancho de banda con el protocolo de depuración de Chromium ( Network.emulateNetworkConditions ). Antes de cada ejecución se mide el tiempo de ida y vuelta de GET /api/health desde el navegador y se registra; si se desvía de la tolerancia fijada en el piloto, la ejecución se invalida. \[PILOTO\] comprobar que la latencia emulada se refleja en request.timing() .
>
> **Modo B (corte silencioso, exploratorio).** Se abortan las peticiones a /api/ con page.route , de modo que el navegador sigue reportando conexión y no emite online al restaurarla.
>
> **Fallas de solicitud inyectadas (celda 5-7).** Con una semilla registrada, una fracción provisional de las solicitudes POST se aborta **antes** de llegar al servidor o se reenvía al servidor y se descarta la respuesta (respuesta perdida). Es una aproximación a nivel de aplicación a la pérdida de paquetes. **Incompatibilidad conocida.** La interceptación de peticiones ( page.route , modo B, celda 5-7 y S4c) no se combina con la emulación de latencia: esas celdas se ejecutan en R0. Se confirma en el piloto.
>
> **No se cubre** la pérdida de paquetes a nivel de red ni redes reales (3.2.11).
>
> La red entre el generador de carga k6 y la API no se degrada: S1 a S4 miden el sistema en red local.
>
> **3.2.6. Hardware y condiciones de infraestructura**
>
> Una sola máquina, sin otras cargas, con modelo de CPU, núcleos, RAM, almacenamiento, SO y versiones de Docker, Chromium, Playwright y k6 registrados. El docker-compose.yml del proyecto no define límites de recursos y no se modifica; el hardware se documenta como condición. La carga se genera con un número de clientes virtuales que no sature la CPU (se comprueba su uso en cada ejecución). Las imágenes se **construyen una vez** a partir del commit fijado y se reutilizan, porque el repositorio no incluye archivos de bloqueo de dependencias ( Cargo.lock , package-lock.json ); así se evita que dos compilaciones resuelvan versiones distintas.
>
> **3.2.7. Definiciones operativas de las métricas y recolección de datos**
>
> **M1. Rendimiento y tiempo de procesamiento (S1, S2).**
>
> *T = N / t*: *N* respuestas 2xx de POST /api/reservations durante la **ventana de medición** (tras el calentamiento) y *t* la duración de la ventana. Para S1 se reporta además la tasa de lecturas 2xx por segundo (no se compara con la meta de reservas).
>
> Tiempo de procesamiento: http_req_duration de k6 por operación (etiqueta), con p50, p95 y p99 calculados a partir de los datos crudos de cada petición de la ventana (salida --out csv ). Incluye pila local, API y base de datos; no incluye nginx, porque k6 consulta la API directamente. Las reservas de S2 usan combinaciones únicas de experiencia y fecha futura, con una persona cada una, para que la capacidad no se agote.
>
> **M2. Recuperación (*Ls*) y velocidad de vaciado (S5).** *tr*: instante en que el controlador restablece la conexión. *tf*: instante de la **última respuesta 2xx** del lote observada en el navegador, con la cola vacía. *Ls = tf − tr*. Velocidad de vaciado = solicitudes del lote procesadas con éxito / *Ls*. Como *tf* se toma del propio navegador, **no se consulta periódicamente al servidor**, lo que evita perturbar la medición. La hora de created_at de cada reserva (reloj del

7 / 15

> servidor, misma máquina) se usa solo como verificación cruzada del orden. La resolución es de milisegundos y la limita la latencia de los eventos del controlador, despreciable frente a los segundos de *Ls*. \[PILOTO\] verificar.
>
> **M3. Éxito y errores de sincronización (S5).** Cada solicitud del lote se clasifica en una categoría excluyente:

<table>
<colgroup>
<col style="width: 20%" />
<col style="width: 60%" />
<col style="width: 18%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Categoría</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Definición</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>¿Cuenta como error (<em>E</em>)?</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Éxito</p>
</blockquote></th>
<th><blockquote>
<p>Persistida exactamente una vez, con contenido igual al generado</p>
</blockquote></th>
<th><blockquote>
<p>No</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>Rechazo de negocio esperado</p>
</blockquote></th>
<th><blockquote>
<p>Rechazada por una regla prevista (cupo agotado en el lote mixto)</p>
</blockquote></th>
<th><blockquote>
<p>No</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Pérdida</p>
</blockquote></th>
<th><blockquote>
<p>No está persistida y salió de la cola</p>
</blockquote></th>
<th><blockquote>
<p>Sí</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>Duplicación</p>
</blockquote></th>
<th><blockquote>
<p>Persistida más de una vez</p>
</blockquote></th>
<th><blockquote>
<p>Sí</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Divergencia</p>
</blockquote></th>
<th><blockquote>
<p>Persistida con contenido distinto del generado (nombre, correo, personas, fecha, experiencia)</p>
</blockquote></th>
<th><blockquote>
<p>Sí</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>Rechazo inesperado</p>
</blockquote></th>
<th><blockquote>
<p>Rechazada por una regla que no debía aplicar</p>
</blockquote></th>
<th><blockquote>
<p>Sí</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>No convergida</p>
</blockquote></th>
<th><blockquote>
<p>Sigue en la cola al cerrar la <strong>ventana de convergencia</strong></p>
</blockquote></th>
<th><blockquote>
<p>Sí, reportada por separado</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

> *TE = (E / S) × 100*, donde *S* es el número de solicitudes del lote. La ventana de convergencia (provisional: 180 s tras *tr*) se fija en el piloto a partir del tiempo de vaciado observado, dado que la cola es secuencial. Se reporta *TE* por ejecución y la tasa agregada con intervalo de Wilson. Las metas «éxito ≥ 95 %» y «errores \< 5 %» son complementarias y se evalúan con esta misma medida.
>
> **M4. Integridad y duplicados (S3, S4).**
>
> *Sobreventa* = personas confirmadas − capacidad del cupo (debe ser ≤ 0).
>
> *Ocupación final* = personas confirmadas / capacidad, cuando la demanda supera la capacidad.
>
> *Efectos por clave*: reservas persistidas por cada clave de idempotencia (el valor correcto es 1) y consistencia de la respuesta en la repetición (misma reserva; remaining puede variar si otras reservas ocurrieron entre ambas).
>
> En S3 cada respuesta se clasifica por código y texto: aceptada, rechazo por cupo, rechazo por contención (agotamiento de reintentos) u otro. Se confirma el texto en S0.
>
> **M5. Consumo de recursos (S1, S2).** RAM y CPU de los contenedores api y couchdb con docker stats , muestreados cada segundo durante la ventana y resumidos por ejecución (media, p95 y máximo). Se informa el valor de memoria que Docker reporta; la CPU se expresa respecto de un núcleo y puede superar el 100 %. Se separan API y base de datos.
>
> **Métricas internas.** GET /api/metrics se consulta solo **antes y después** de cada ejecución, para contrastar el total de solicitudes con el del generador. No se usa como fuente principal: es agregado, entero, reiniciable y cuenta sus propias consultas.
>
> **Conciliación (oráculo de verdad).** El controlador genera, con la semilla, la lista de solicitudes esperadas (nombre único por solicitud, correo con dominio example.test , personas, experiencia y fecha) y la guarda en un archivo **antes** de enviarlas. Las claves de idempotencia se observan en las peticiones salientes y en el almacén de IndexedDB (lectura). Al cerrar la ventana se hace **una sola** lectura de GET /api/reservations y se compara con la lista esperada. Esa lectura recorre todos los documentos de cupo, por lo que solo se realiza al final de la ejecución.

8 / 15

> **Resumen de recolección.**

<table>
<colgroup>
<col style="width: 20%" />
<col style="width: 38%" />
<col style="width: 24%" />
<col style="width: 15%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Métrica</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Fuente</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Cálculo</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Salida</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p><em>T</em> y percentiles</p>
</blockquote></th>
<th><blockquote>
<p>k6 ( --out csv )</p>
</blockquote></th>
<th><blockquote>
<p><em>N/t</em>; percentiles por operación</p>
</blockquote></th>
<th><blockquote>
<p>CSV por ejecución</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p><em>Ls</em> y vaciado</p>
</blockquote></th>
<th><blockquote>
<p>Eventos del controlador (<em>tr</em>) y del navegador (<em>tf</em>)</p>
</blockquote></th>
<th><blockquote>
<p><em>tf − tr</em>; solicitudes / <em>Ls</em></p>
</blockquote></th>
<th><blockquote>
<p>CSV por ejecución</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p><em>TE</em> y clasificación</p>
</blockquote></th>
<th><blockquote>
<p>Lista esperada y conciliación</p>
</blockquote></th>
<th><blockquote>
<p>Categorías; <em>E/S × 100</em></p>
</blockquote></th>
<th><blockquote>
<p>CSV por ejecución</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>Sobreventa y duplicados</p>
</blockquote></th>
<th><blockquote>
<p>Conciliación con GET /api/reservations</p>
</blockquote></th>
<th><blockquote>
<p>Conteos por cupo y por clave</p>
</blockquote></th>
<th><blockquote>
<p>CSV por ejecución</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>RAM y CPU</p>
</blockquote></th>
<th><blockquote>
<p>docker stats</p>
</blockquote></th>
<th><blockquote>
<p>Media, p95 y máximo</p>
</blockquote></th>
<th><blockquote>
<p>CSV por ejecución</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

> **Mediciones descartadas por no poder obtenerse de forma confiable.** Número de reintentos internos por conflicto de versión (no se exponen en el contrato); tiempo de procesamiento interno del servidor por solicitud (solo hay un promedio agregado); consumo de recursos por solicitud; pérdida de paquetes a nivel de red; comportamiento en dispositivos móviles reales, en otros navegadores o con desalojo de almacenamiento.
>
> **3.2.8. Procedimiento de una ejecución**
>
> 1\. **Estado limpio:** docker compose -p \<proyecto fijo\> down -v y arranque con las imágenes ya construidas; las variables de entorno (credenciales del laboratorio y clave de administración) se pasan por la línea de comandos, sin modificar archivos del proyecto. La API vuelve a crear las seis experiencias demostrativas.
>
> 2\. **Verificación de salud** ( /api/health ) y, en las celdas con latencia, del perfil de red.
>
> 3\. **Preparación** de los datos de la celda con la semilla (por ejemplo, cupo agotado de antemano para el lote mixto, mediante llamadas normales a la API). 4. **Calentamiento** (provisional: 15 s en S1 y S2), descartado del análisis.
>
> 5\. **Ventana de medición** según el escenario (provisional: 60 s en S1 y S2).
>
> 6\. **Conciliación** con el registro esperado.
>
> 7\. **Exportación** de datos crudos, parámetros y marcas de tiempo a la carpeta de resultados, un archivo por ejecución.
>
> 8\. **Pausa fija** antes de la siguiente.
>
> **Criterios previos de invalidación** (definidos antes de medir): uso de CPU del generador por encima del umbral fijado en el piloto; fallo de un contenedor ajeno al experimento; perfil de red fuera de tolerancia; procesos externos que compitan por el equipo. Toda ejecución descartada se repite y se registra con su motivo; **no se descartan ejecuciones por su resultado**.
>
> **3.2.9. Control de sesgos e impacto de la observación**

<table>
<colgroup>
<col style="width: 24%" />
<col style="width: 75%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Riesgo</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Medida</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Sesgo por orden o deriva del equipo</p>
</blockquote></th>
<th><blockquote>
<p>Orden aleatorio de celdas en cada bloque; estado limpio por ejecución</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>El generador compite con el sistema</p>
</blockquote></th>
<th><blockquote>
<p>Pocos clientes virtuales, comprobación de su CPU en cada ejecución, k6 y navegador <strong>nunca</strong> en simultáneo</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>El muestreador de recursos altera la medición</p>
</blockquote></th>
<th><blockquote>
<p>Muestreo cada segundo con una sola herramienta ligera; no se usan otras herramientas de monitoreo en paralelo</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

<table>
<colgroup>
<col style="width: 24%" />
<col style="width: 75%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Riesgo</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Medida</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>La conciliación perturba el sistema</p>
</blockquote></th>
<th><blockquote>
<p>Una sola lectura al final de la ejecución, fuera de la ventana de medición; sin sondeo periódico</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>GET /api/metrics altera los contadores</p>
</blockquote></th>
<th><blockquote>
<p>Solo dos consultas por ejecución, antes y después</p>
</blockquote></th>
</tr>
<tr class="odd">
<th>El controlador de navegador añade retardos</th>
<th><blockquote>
<p>Los tiempos de petición se toman de request.timing() ; los de recuperación son de segundos, muy superiores a los retardos del controlador</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>Datos acumulados alteran la memoria</p>
</blockquote></th>
<th><blockquote>
<p>Reinicio limpio por ejecución</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Fecha UTC frente a fecha local</p>
</blockquote></th>
<th><blockquote>
<p>Fechas futuras en todas las pruebas</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>Resultados no auditables</p>
</blockquote></th>
<th><blockquote>
<p>Lista esperada generada antes del envío, datos crudos conservados, manifiesto por ejecución</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Flexibilidad analítica</p>
</blockquote></th>
<th><blockquote>
<p>Plan de análisis versionado antes del experimento definitivo</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

> **3.2.10. Plan de análisis estadístico**
>
> El plan se redacta y versiona **antes** del experimento definitivo.
>
> 1\. **Unidad de análisis:** la ejecución. Para *TE* se usa la tasa por ejecución y la agregada con intervalo de Wilson.
>
> 2\. **Descripción:** media, mediana, desviación estándar, rango intercuartílico y extremos por celda.
>
> 3\. **Metas y criterios de corrección:** se evalúan con los intervalos de confianza del 95 % por *bootstrap* (Efron y Tibshirani, 1993) y las reglas de la sección 3.1.5; las violaciones de integridad se reportan como conteos, sin prueba estadística.
>
> 4\. **Efecto de la carga y de la red (exploratorio):** *T* y percentiles entre L1, L2 y L3 con la prueba de Kruskal-Wallis; *Ls* entre R0, R1 y R2 con la prueba de Friedman (los perfiles se ejecutan en cada bloque, por lo que las observaciones son pareadas). Si resultan significativas, comparaciones por pares con la prueba de Wilcoxon y corrección de Holm (1979), α = 0,05. Se informa el tamaño del efecto con su intervalo.
>
> 5\. **Relación *Ls*-lote (PE2):** ajuste lineal descriptivo de *Ls* frente al tamaño del lote y a la latencia, sin pruebas de significación. 6. **Casos sin varianza:** si una métrica es constante (por ejemplo, *TE* = 0 en todas las ejecuciones), se reporta de forma descriptiva y no se fuerza una prueba.
>
> 7\. **Reporte:** se informan todos los análisis, incluidos los no significativos. Los análisis no previstos se rotulan como **exploratorios**. El análisis se hace fuera del sistema, con Python (por ejemplo, pandas y SciPy), versionado junto con los datos.
>
> **3.3. Entorno experimental reproducible**
>
> **3.3.1. Componentes y funciones**

<table>
<colgroup>
<col style="width: 14%" />
<col style="width: 27%" />
<col style="width: 58%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Componente</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Tecnología</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Función</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>k6</p>
</blockquote></th>
<th><blockquote>
<p>grafana/k6:0.54.0</p>
</blockquote></th>
<th><blockquote>
<p>Generación de carga HTTP en S0 a S4</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>pwa-driver</p>
</blockquote></th>
<th><blockquote>
<p>Playwright (Chromium) con Node.js/TypeScript</p>
</blockquote></th>
<th><blockquote>
<p>Ejecuta la PWA real: crea solicitudes sin conexión, controla la red (3.2.5), registra eventos y tiempos</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>sampler</p>
</blockquote></th>
<th><blockquote>
<p>Script con docker stats</p>
</blockquote></th>
<th><blockquote>
<p>Muestreo de CPU y RAM cada segundo</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>reconciler</p>
</blockquote></th>
<th><blockquote>
<p>Script de solo lectura</p>
</blockquote></th>
<th><blockquote>
<p>Lee GET /api/reservations y compara con la lista esperada</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>datagen</p>
</blockquote></th>
<th><blockquote>
<p>Script con semilla</p>
</blockquote></th>
<th><blockquote>
<p>Genera solicitudes sintéticas y fechas futuras</p>
</blockquote></th>
</tr>
<tr class="header">
<th>orchestrator</th>
<th><blockquote>
<p>Script (shell o Node.js)</p>
</blockquote></th>
<th><blockquote>
<p>Semillas, orden de celdas, estado limpio, ejecución y exportación</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>analysis</p>
</blockquote></th>
<th><blockquote>
<p>Python (pandas, SciPy)</p>
</blockquote></th>
<th><blockquote>
<p>Cálculo de métricas y estadística</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

**3.3.2. Diagrama del entorno**

<img src="/mnt/data/documentos_markdown/media_Fase__3/media/image1.png" style="width:10.58333in;height:4.98958in" />

> Las pruebas HTTP de carga consultan la API directamente (puerto 8080); las pruebas con navegador pasan por nginx (puerto 3000), como un usuario real. No existe replicación: el cliente solo se comunica con la API por HTTP.
>
> **3.3.3. Ejecución sobre el proyecto**
>
> Esquema ilustrativo, no ejecutado ni completo. Un nombre de proyecto fijo hace predecible el de la red de Docker.

12 / 15

> \# Construcción única de las imágenes (commit fijado) y registro de sus identificadores
>
> docker compose -p raices-eval build
>
> docker image ls --digests \| tee manifest/imagenes.txt
>
> \# Estado limpio por ejecución; credenciales del laboratorio por variables de entorno
>
> docker compose -p raices-eval down -v
>
> COUCHDB_PASSWORD=\<lab\> ADMIN_KEY=\<lab\> docker compose -p raices-eval up -d
>
> \# Carga HTTP con guiones externos, dentro de la red del proyecto
>
> docker run --rm --network raices-eval_default \\
>
> -v "\$PWD/k6:/scripts:ro" -v "\$PWD/results:/results" \\
>
> -e API_URL=http://api:8080 grafana/k6:0.54.0 \\
>
> run --out csv=/results/s2_L2_run01.csv /scripts/s2_escritura.js
>
> Esquema ilustrativo de control de red con Playwright (no implementado):
>
> // Modo A: corte con eventos
>
> await context.setOffline(true);
>
> /\* ... crear B solicitudes desde la interfaz ... \*/
>
> const tr = performance.now();
>
> await context.setOffline(false); // dispara el evento "online"
>
> // Perfil R2: latencia y ancho de banda (protocolo de depuración de Chromium)
>
> const cdp = await context.newCDPSession(page);
>
> await cdp.send('Network.emulateNetworkConditions', {
>
> offline: false, latency: 500,
>
> downloadThroughput: 32 \* 1024, uploadThroughput: 32 \* 1024,
>
> });
>
> // Modo B (exploratorio): corte silencioso, el navegador sigue "en línea"
>
> await page.route('\*\*/api/\*\*', r =\> r.abort('failed'));
>
> **3.3.4. Paquete de reproducibilidad**
>
> El repositorio de evaluación contendrá, además de los guiones: el commit del sistema y los identificadores de las imágenes construidas; las versiones de Docker, k6, Node.js, Playwright y Chromium; un .env.example con plantillas sin valores reales (el proyecto no incluye uno); la lista de semillas y el orden de

13 / 15

> celdas por bloque; el manifiesto de cada ejecución (parámetros, perfil de red verificado, hardware, marcas de tiempo); los datos crudos y procesados, incluidas las ejecuciones descartadas y su motivo; el plan de análisis; y un README con un comando para el piloto y otro para el experimento completo.
>
> **3.4. Consideraciones éticas y de seguridad**
>
> El estudio **no involucra personas ni datos reales de terceros.**
>
> **Datos sintéticos:** nombres y correos ficticios con dominios reservados para pruebas ( example.test ); el catálogo inicial es demostrativo. **Instancia aislada:** el experimento usa una base de datos nueva, creada en cada ejecución y destruida después; nunca se conecta a datos del proyecto. **Credenciales:** exclusivas del laboratorio, pasadas por variables de entorno, fuera del control de versiones, y rotadas al terminar. Los registros y resultados se revisan para que no contengan secretos. Las claves de ejemplo del proyecto no se utilizan.
>
> **Datos locales del navegador:** el sistema no cifra IndexedDB; en el laboratorio solo hay datos sintéticos, y los perfiles del navegador automatizado se destruyen al terminar cada ejecución.
>
> **Pagos:** no existen en el sistema; no se manejan datos de tarjetas.
>
> **Presentación transparente:** se reportan todos los resultados, favorables o no; se publican datos crudos, manifiesto y scripts; se distingue el análisis confirmatorio del exploratorio; se declaran las metas no alcanzadas; no se presentan resultados de laboratorio como mediciones de campo; y se documentan, con fecha y justificación, los cambios respecto de este diseño (parámetros ajustados tras el piloto, celdas suprimidas, puntos \[PILOTO\] resueltos).
>
> **Hallazgos sobre el sistema:** cualquier incumplimiento de integridad (sobreventa, duplicados) se reporta con sus datos, sin generalizarlo a las tecnologías empleadas.
>
> **Síntesis metodológica**

<table>
<colgroup>
<col style="width: 24%" />
<col style="width: 75%" />
</colgroup>
<thead>
<tr class="header">
<th><blockquote>
<p><strong>Elemento</strong></p>
</blockquote></th>
<th><blockquote>
<p><strong>Decisión</strong></p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Tipo de estudio</p>
</blockquote></th>
<th><blockquote>
<p>Evaluación experimental de laboratorio de un solo sistema, con bloques de repetición y orden aleatorio</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>Sistema evaluado</p>
</blockquote></th>
<th><blockquote>
<p>Raíces SV existente, sin modificar; sin arquitectura de comparación</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Pregunta</p>
</blockquote></th>
<th><blockquote>
<p>¿En qué medida cumple las metas de rendimiento, integridad y recuperación de la Fase 1?</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>Hipótesis</p>
</blockquote></th>
<th><blockquote>
<p>H-R rendimiento · H-I integridad · H-D duplicados · H-C recuperación · H-M recursos; PE1 a PE4 exploratorias</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Escenarios</p>
</blockquote></th>
<th><blockquote>
<p>S0 verificación · S1 lectura · S2 escritura · S3 contención · S4 duplicados · S5 cola ante interrupciones</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>Clientes de prueba</p>
</blockquote></th>
<th><blockquote>
<p>k6 (HTTP) y Playwright con la PWA real</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Control de red</p>
</blockquote></th>
<th><blockquote>
<p>Modo offline del navegador, latencia y ancho de banda emulados en Chromium, corte silencioso y fallas inyectadas; sin tc</p>
</blockquote></th>
</tr>
<tr class="header">
<th><blockquote>
<p>Medición</p>
</blockquote></th>
<th><blockquote>
<p>k6 ( --out csv ), eventos del navegador, docker stats y una conciliación final; sin sondeo del servidor</p>
</blockquote></th>
</tr>
<tr class="odd">
<th><blockquote>
<p>Análisis</p>
</blockquote></th>
<th><blockquote>
<p>Intervalos <em>bootstrap</em> frente a las metas, Wilson para tasas, Kruskal-Wallis y Friedman con Holm en lo exploratorio</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

<table>
<colgroup>
<col style="width: 24%" />
<col style="width: 75%" />
</colgroup>
<thead>
<tr class="header">
<th>Pendiente antes del experimento definitivo</th>
<th><blockquote>
<p>Preparar las herramientas externas, ejecutar el piloto (3 repeticiones), resolver los puntos [PILOTO] , fijar parámetros y plan de análisis</p>
</blockquote></th>
</tr>
</thead>
<tbody>
</tbody>
</table>

> **Referencias**
>
> Apache CouchDB. (s. f.). *Documents*. Apache Software Foundation. <u>https://docs.couchdb.org/en/stable/api/document/common.html</u> Docker. (s. f.). *Docker Compose*. <u>https://docs.docker.com/compose/</u>
>
> Efron, B., y Tibshirani, R. J. (1993). *An introduction to the bootstrap*. Chapman & Hall.
>
> Grafana Labs. (s. f.). *Grafana k6 documentation*. <u>https://grafana.com/docs/k6/latest/</u>
>
> Holm, S. (1979). A simple sequentially rejective multiple test procedure. *Scandinavian Journal of Statistics, 6*(2), 65–70.
>
> Kalibera, T., y Jones, R. (2013). Rigorous benchmarking in reasonable time. En *Proceedings of the 2013 International Symposium on Memory Management (ISMM '13)* (pp. 63–74). ACM. <u>https://doi.org/10.1145/2491894.2464160</u>
>
> Kung, H. T., y Robinson, J. T. (1981). On optimistic methods for concurrency control. *ACM Transactions on Database Systems, 6*(2), 213–226. <u>https://doi.org/10.1145/319566.319567</u>
>
> Microsoft. (s. f.). *Playwright documentation*. <u>https://playwright.dev/</u>
