# Fase 3: Diseño Metodológico y Experimental

**Proyecto:** Raíces SV — Plataforma de reservas y experiencias para micronegocios de ecoturismo local
**Asignatura:** Bases de Datos II — Universidad de El Salvador, Facultad Multidisciplinaria de Occidente
**Sistema evaluado (implementación existente):** PWA en TypeScript y Vite · almacenamiento local en IndexedDB · cola HTTP secuencial de solicitudes pendientes con idempotencia · API REST en Rust con Axum · Apache CouchDB con control de concurrencia optimista por revisiones

> **Alcance y estado.** Esta fase describe **cómo** se realizará la experimentación. No contiene resultados: ninguna prueba descrita aquí se ha ejecutado. Todos los valores numéricos (límites de recursos, perfiles de red, número de repeticiones, tamaños de lote) son **parámetros de diseño provisionales**, no mediciones ni estimaciones del comportamiento esperado, y se confirmarán o ajustarán en una prueba piloto antes del experimento definitivo.
>
> **Regla de no intervención.** El software existente no se modifica en ningún punto de este diseño: ni su código fuente, ni su base de datos o estructura, ni su configuración, dependencias o arquitectura. Todo lo que este documento propone construir (arquitectura de referencia, simuladores, scripts, orquestación, análisis) vive en un **repositorio experimental separado** y toma el sistema existente como una caja que se ejecuta tal como está, en una versión (commit) fijada.
>
> **Estado de la verificación en el código.** Esta versión se redactó a partir de la descripción de la arquitectura vigente proporcionada por el equipo. La comprobación línea a línea de cada elemento contra el repositorio **está pendiente**; la sección 3.0.2 lista qué debe confirmarse. Donde el diseño depende de un detalle del código que no se ha verificado (nombres de rutas, de cabeceras, estructura de documentos, política de reintentos), se escribe un marcador `[VERIFICAR]` en lugar de suponerlo.
>
> Las hipótesis de esta fase corresponden a la **pregunta técnica de la Fase 1 (sección 2)**, interpretada de forma operativa según la sección 3.1.2. La hipótesis de ocupación de la sección 1.1 de la Fase 1 queda fuera de este diseño de laboratorio. Esta fase es coherente con la Fase 2 corregida, en particular con su sección 2.2.8: la replicación de CouchDB entre navegador y servidor, los CRDT y la Background Synchronization API **no** forman parte del sistema evaluado.

---

## 3.0. Punto de partida: sistema existente y elementos por construir

### 3.0.1. Lo que existe y lo que se propone

| Elemento | Estado | Observación |
|---|---|---|
| PWA con TypeScript y Vite | **Existe** (según descripción del equipo) | Cliente que se ejecuta en el navegador |
| Almacenamiento local en IndexedDB | **Existe** | Conserva las operaciones pendientes |
| Cola HTTP secuencial y envío al recuperar la conexión | **Existe** | El disparador de reenvío y la política de reintentos son `[VERIFICAR]` |
| Idempotencia de solicitudes | **Existe** | Nombre de la cabecera o campo y semántica exacta `[VERIFICAR]` |
| API REST en Rust con Axum | **Existe** | Contrato HTTP (rutas, cuerpos, códigos) `[VERIFICAR]` |
| Apache CouchDB y control optimista por revisiones | **Existe** | Estructura de documentos y uso de `_rev` y respuestas 409 `[VERIFICAR]` |
| Arquitectura de referencia Node.js + PostgreSQL (AR) | **No existe; se construirá por separado** | Implementación experimental; no forma parte del proyecto |
| Especificación del contrato observable del sistema | **No existe; se redactará** | Derivada de la lectura del código y de pruebas de caja negra |
| Controlador de cliente para carga y sincronización (`queue-driver`) | **No existe; se construirá** | Reproduce el comportamiento de la cola; no es el cliente real |
| Pruebas con navegador real automatizado (`pwa-e2e`) | **No existe; se construirá** | Usa la PWA real sin modificarla |
| Entorno Docker Compose del experimento | **No existe; se construirá** | Repositorio experimental |
| Scripts de red (`tc`), orquestador, oráculo, observador y análisis | **No existen; se construirán** | Repositorio experimental |
| Generador de datos sintéticos | **No existe; se construirá** | Con semilla registrada |

### 3.0.2. Elementos que deben verificarse en el repositorio antes del piloto

1. Rutas, métodos, cuerpos y códigos de respuesta de la API que usa el cliente (contrato observable).
2. Mecanismo de idempotencia: nombre de la cabecera o campo, generación de la clave en el cliente, y comportamiento del servidor ante la repetición (respuesta devuelta, código, duración del registro de claves).
3. Comportamiento de la cola: orden de envío, procesamiento secuencial, qué dispara el reenvío (evento `online`, temporizador u otro), intervalos y número de reintentos, y tratamiento de errores 4xx y 5xx.
4. Estructura de los documentos en CouchDB, uso de `_rev` y manejo de respuestas 409, y si el backend reintenta ante conflictos.
5. Dónde se aplican las reglas de negocio (validación, cupos) y si el backend actúa como único árbitro.
6. Si la API exige autenticación y cómo se configura la URL del servidor en el cliente (por ejemplo, en tiempo de compilación o de ejecución).
7. Si el repositorio ya incluye contenedores o scripts de arranque; de no existir, se escriben en el repositorio experimental.
8. Si el cliente cifra o no los datos almacenados localmente; **no se asume** que lo haga.

---

## 3.1. Formulación de hipótesis causales

### 3.1.1. Hipótesis generales

**Hipótesis nula (H0).** La arquitectura existente (Rust con Axum y Apache CouchDB, con el cliente PWA y su cola de solicitudes pendientes) no presenta mejoras estadísticamente significativas en el rendimiento de procesamiento ni en la reducción de errores de sincronización frente a una arquitectura de referencia tradicional (Node.js y PostgreSQL) que atiende el mismo contrato HTTP, bajo las mismas condiciones simuladas.

**Hipótesis alternativa (H1).** La arquitectura existente presenta mejoras estadísticamente significativas en el rendimiento de procesamiento y en la reducción de errores de sincronización frente a la arquitectura de referencia, bajo las mismas condiciones simuladas.

### 3.1.2. Definición de las arquitecturas comparadas

| Arquitectura | Código | Componentes | Estado |
|---|---|---|---|
| **Propuesta (sistema existente)** | **AP** | PWA (TypeScript/Vite) con IndexedDB y cola HTTP idempotente · API en Rust (Axum) · Apache CouchDB | Existe; no se modifica |
| **Referencia (tradicional centralizada relacional)** | **AR** | API monolítica en Node.js/TypeScript · PostgreSQL, que implementa el **mismo contrato HTTP** que la API de AP | **No existe**; implementación experimental por construir |
| *Variante de control (opcional)* | *AR-Rust* | API en Rust · PostgreSQL | **No existe**; solo si el tiempo lo permite, para separar el efecto del lenguaje del efecto del motor de datos (3.2.9) |

**Interpretación operativa de la pregunta de la Fase 1.** La Fase 1 formula la pregunta en términos de «persistencia local y sincronización distribuida mediante Apache CouchDB». En el sistema existente, la persistencia local y el reenvío de pendientes los realiza el **cliente** (IndexedDB y cola HTTP con idempotencia), común a ambas arquitecturas si AR respeta el mismo contrato; lo que difiere es la **pila del servidor**: lenguaje, framework y base de datos, y con ellos la forma de garantizar la idempotencia y de arbitrar los cupos (revisiones de CouchDB frente a transacciones y restricciones en PostgreSQL). Por ello, las diferencias observadas se atribuirán a la pila del servidor, no al cliente. La Fase 1 no se modifica.

**Decisiones de diseño que condicionan la validez:**

1. **Paridad de contrato.** AR solo es comparable si atiende las mismas solicitudes y devuelve respuestas equivalentes (rutas, cuerpos, códigos y semántica de idempotencia), de modo que el mismo cliente pueda dirigirse a AP o a AR **sin modificarlo**. La paridad se comprueba con pruebas de aceptación en el piloto (3.2.2, escenario S0).
2. **Criterio de viabilidad de AR.** Si el cliente depende de elementos propios de CouchDB (por ejemplo, devuelve y reenvía `_rev`) que AR no pueda emular sin alterar el cliente, se declarará la comparación **no viable en ese aspecto**. En ese caso, el estudio se limitará a evaluar AP frente a las metas de la Fase 1 (sección 4.3) de forma descriptiva, sin hipótesis comparativas, y se documentará el motivo.
3. **La unidad de comparación es la pila completa del servidor.** AP y AR difieren a la vez en lenguaje, framework y base de datos. Un efecto observado se atribuye al *conjunto*, no a Rust ni a CouchDB por separado (limitación declarada en 3.2.9 y 3.2.11).
4. **Calidad equivalente de AR.** AR se construye por un integrante distinto del que revise su código, con las reglas simétricas de ajuste de 3.2.9. Una deficiencia de implementación en AR no debe interpretarse como ventaja de AP.

### 3.1.3. Variables

| Tipo | Variable | Niveles / definición |
|---|---|---|
| **Independiente principal** | Arquitectura del servidor | AP, AR (y AR-Rust si se ejecuta la variante) |
| **Independiente secundaria (factores de escenario)** | Perfil de red | P0 estable · P1 ancho de banda limitado · P2 pérdida de paquetes · P3 interrupciones cíclicas · P4 compuesto «rural» (3.2.5) |
| | Nivel de carga (concurrencia) | L1 baja · L2 media · L3 alta (clientes virtuales concurrentes; valores por fijar en el piloto) |
| | Tamaño del lote pendiente | B1 y B2 solicitudes acumuladas sin conexión (provisional: 20 y 100) |
| **Dependiente (métricas principales)** | M1. Rendimiento de procesamiento | Throughput *T* y tiempo de procesamiento por solicitud (percentiles) |
| | M2. Recuperación y procesamiento de pendientes | *Ls = tf − tr* (Fase 1, sección 2.2.1) |
| | M3. Solicitudes exitosas y fallidas | Tasa de éxito y tasa de errores de sincronización *TE* |
| | M4. Consumo de recursos | Memoria RAM (MB) y CPU (%) de API y base de datos |
| | M5. Comportamiento ante duplicados | Efectos persistidos por clave de idempotencia y consistencia de la respuesta |
| **Dependiente (secundarias)** | Throughput de sincronización | Solicitudes pendientes procesadas por segundo durante el vaciado de la cola |
| | Integridad de cupos | Reservas que exceden el cupo |
| | Conflictos de versión | Cantidad de respuestas 409 observadas, solo si el contrato las expone (AP) |
| **Controladas** | Hardware y sistema | Misma máquina física, mismo SO y kernel, misma versión de Docker |
| | Recursos por contenedor | Mismos límites de CPU y memoria para los componentes equivalentes |
| | Software | Versión (commit) fijada del sistema existente; imágenes fijadas por *digest*; Rust en modo *release* y `NODE_ENV=production` |
| | Datos y carga | Mismo generador sintético, mismas semillas, misma mezcla de operaciones, mismo tamaño de documentos |
| | Durabilidad | Ambas bases con escritura durable en disco con la configuración por defecto de cada motor |
| | Cliente | Mismo comportamiento de cola y de reintentos para ambas arquitecturas (el cliente existente o su reproducción verificada, 3.3.1) |
| | Procedimiento | Misma duración, calentamiento, reinicio del estado entre ejecuciones y frecuencia de muestreo |

### 3.1.4. Hipótesis operacionalizadas

La H0 y la H1 se descomponen en hipótesis estadísticas por métrica. Las dos primeras formalizan el enunciado general; la tercera y la cuarta no presuponen un sentido del efecto.

| Código | Métrica | Escenario | H0 estadística | H1 estadística | Tipo |
|---|---|---|---|---|---|
| **H-T** | Throughput *T* | S1 | *T*AP ≤ *T*AR | *T*AP > *T*AR | Confirmatoria, unilateral |
| **H-E** | Tasa de errores *TE* | S2 y S3 | *TE*AP ≥ *TE*AR | *TE*AP < *TE*AR | Confirmatoria, unilateral |
| **H-L** | Tiempo de recuperación *Ls* | S2 y S3 | *Ls*AP = *Ls*AR | *Ls*AP ≠ *Ls*AR | Principal, bilateral |
| **H-R** | RAM y CPU | S1 y S3 | Sin diferencia | Diferencia en algún sentido | Principal, bilateral |

**Criterios de corrección (no son pruebas de hipótesis).** En S4 y S5, tanto AP como AR deben cumplir: **cero** reservas por encima del cupo y **cero** efectos duplicados por clave de idempotencia. Cualquier incumplimiento se reporta como **defecto de la implementación** correspondiente, con los datos que lo respaldan, y no como una diferencia estadística.

**Regla de decisión global.** Se rechaza la H0 general **solo si** se rechazan simultáneamente H-T y H-E, cada una con α = 0,05. Se trata de una prueba de unión-intersección, que no exige corregir α por la conjunción (Berger y Hsu, 1996). Si solo una se cumple, la conclusión será parcial y se reportará como tal. La evaluación se hace **por perfil de red**, de modo que pueda haber mejora en unas condiciones y no en otras.

**Sentido de las hipótesis y efecto de suelo.** El sentido unilateral de H-T y H-E replica el enunciado de la Fase 1. No se afirma que se cumplirá: la Fase 2 (sección 2.3.4) advierte que, si el cuello de botella no está en el backend, la ventaja de Rust puede ser limitada. Además, como el cliente es común y ambas arquitecturas incorporan idempotencia, es posible que *TE* sea cero o casi cero en ambas; en ese caso H-E no podrá rechazarse y la conclusión será parcial (3.2.10, punto 6). Un resultado desfavorable o nulo es un resultado válido (3.4.6).

---

## 3.2. Diseño experimental y control de variables

### 3.2.1. Tipo de diseño

Experimento controlado de laboratorio, **comparativo y por bloques completos aleatorizados**:

- Cada **bloque** corresponde a una repetición completa de todas las celdas del experimento (arquitectura × escenario × condición).
- Dentro de cada bloque, el **orden de las celdas se aleatoriza**.
- AP y AR reciben **la misma semilla de datos y de carga** dentro de un bloque, lo que genera observaciones **pareadas** por bloque.

### 3.2.2. Escenarios y celdas

Para mantener el experimento ejecutable en equipos comunes (Fase 1, factibilidad), no se cruzan todos los factores. Se define un escenario de aceptación (S0, que no entra en el análisis comparativo) y cinco escenarios de medición:

| Escenario | Propósito | Factores | Celdas por arquitectura | Métricas principales |
|---|---|---|---|---|
| **S0. Aceptación de paridad** | Comprobar que AR atiende el contrato igual que AP | Mismas solicitudes sobre AP y AR en P0 | No comparativo | Equivalencia de códigos y cuerpos |
| **S1. Carga en red estable** | Rendimiento bajo distintos niveles de concurrencia | Perfil P0 × carga L1, L2, L3 | 3 | M1, M4, latencia p95 |
| **S2. Reenvío de pendientes bajo red degradada** | Confiabilidad y tiempo de procesamiento de pendientes | Perfiles P1–P4 × lote B1 | 4 | M2, M3, throughput de sincronización |
| **S3. Interrupción y recuperación** | Recuperación tras desconexión | Corte de 60 s (provisional) × B1, B2 | 2 | M2, M3, M4 |
| **S4. Reservas concurrentes sobre cupo limitado** | Integridad de cupos | P0, un recurso con cupo fijo y más solicitudes que plazas, con claves distintas | 1 | Sobreventa, rechazos de negocio, latencia |
| **S5. Solicitudes duplicadas** | Comportamiento de la idempotencia | P0 y P2; (a) repetición secuencial de la misma clave, (b) envío concurrente de la misma clave | 2 | M5, M3 |

Con dos arquitecturas, el bloque contiene **24 celdas** (12 por arquitectura). Con *n* = 20 bloques, el experimento equivale a **480 ejecuciones**. Con una duración media provisional de unos 8 minutos por ejecución, incluyendo reinicio, la planificación arroja del orden de 64 horas de ejecución en total (estimación de planificación, no una medición), repartidas en varias sesiones. Si el piloto muestra que el tiempo es inviable, se reducirá *n* o el número de celdas y se documentará el cambio.

**Nota sobre S2 y S3.** Como la cola del sistema procesa las solicitudes **de forma secuencial** `[VERIFICAR]`, el tiempo de vaciado de un lote crece con el número de solicitudes y con el tiempo de ida y vuelta de la red. Por eso los tamaños de lote y la ventana de convergencia (3.2.7) se fijan en el piloto a partir del tiempo de vaciado observado en P0 y P4, y no se adoptan de antemano.

### 3.2.3. Número de repeticiones

- **Piloto:** 5 bloques para depurar scripts, comprobar la paridad de contrato, comprobar que la carga no satura al generador y estimar la varianza de cada métrica.
- **Experimento definitivo:** *n* = 20 bloques como valor inicial; se revisará con un análisis de potencia basado en la varianza del piloto y se fijará **antes** de iniciar el experimento. Los datos del piloto **no** se mezclan con los del experimento definitivo.
- La repetición se hace en dos niveles: ejecuciones independientes (arranque desde estado limpio) y, dentro de cada una, una ventana de medición con muestreo continuo. Esto responde a la recomendación de repetir en varios niveles en evaluaciones de rendimiento (Kalibera y Jones, 2013).

### 3.2.4. Aleatorización

1. Se genera una semilla maestra por bloque con un generador pseudoaleatorio con semilla registrada.
2. Con esa semilla se baraja el orden de las 24 celdas del bloque (algoritmo Fisher-Yates).
3. De la misma semilla se derivan las semillas de datos y de carga, idénticas para AP y AR dentro del bloque.
4. Las semillas y el orden se guardan en el manifiesto de ejecución antes de empezar.
5. El bloque *k + 1* no comienza hasta terminar el bloque *k*, de modo que cualquier deriva temporal del equipo (temperatura, caché del SO) afecta por igual a ambas arquitecturas.

La aleatorización del orden evita que una arquitectura siempre se ejecute «en frío» o «en caliente» y reduce el sesgo por orden y por deriva temporal.

### 3.2.5. Control de las condiciones de red con `tc`

Se usa **Linux Traffic Control con el disciplinador `netem`**, que emula retardo, jitter y pérdida, combinado con `tbf` para limitar ancho de banda (The Linux man-pages project, s. f.). Esta herramienta y los scripts asociados **no existen todavía** y se construyen en el repositorio experimental.

**Perfiles propuestos.** Son parámetros de diseño inspirados en las condiciones que la Fase 1 (sección 1.2.1) describe cualitativamente (microcortes, pérdida de paquetes y picos de latencia superiores a 500 ms). **No son mediciones de las redes rurales salvadoreñas**, y la Fase 1 declara expresamente que esos escenarios son modelos de simulación.

| Perfil | Descripción | Parámetros provisionales |
|---|---|---|
| **P0** | Red estable (referencia) | Sin degradación |
| **P1** | Ancho de banda limitado | Tasa 256 kbit/s, retardo 100 ms |
| **P2** | Pérdida de paquetes | Pérdida 5 %, retardo 200 ms ± 50 ms |
| **P3** | Interrupciones cíclicas | Ciclos de 30 s sin conectividad y 60 s con conectividad (pérdida 100 % en la fase de corte) |
| **P4** | Compuesto «rural» | Retardo 500 ms ± 100 ms, pérdida 3 %, tasa 512 kbit/s |

**Reglas de aplicación:**

- `netem` actúa sobre el tráfico **saliente** de una interfaz. Para que el efecto sea **simétrico**, se aplica a la salida de ambos extremos del enlace cliente–servidor mediante contenedores auxiliares (*sidecars*) con la capacidad `NET_ADMIN` que comparten el espacio de red del contenedor objetivo.
- La degradación se aplica **solo al enlace cliente–servidor**, no a la red interna entre API y base de datos, que representa un centro de datos sin degradación.
- Cada perfil se aplica **con el mismo script** a AP y AR; el script registra la hora de aplicación y de retirada de cada degradación, lo que proporciona *tr*.
- Antes de cada ejecución se **verifica** el perfil con una medición de RTT y pérdida (`ping`) y se registra; una desviación superior a una tolerancia previamente definida invalida la ejecución.
- **Cortes con `tc` y estado de conexión del navegador.** Un corte con pérdida del 100 % mediante `tc` no cambia el estado de conexión que el navegador reporta a la aplicación (la interfaz sigue activa). Si el cliente existente decide reenviar a partir del evento `online` del navegador `[VERIFICAR]`, un corte por `tc` no reproducirá ese disparador. Por ello, en las pruebas con navegador real (3.3.1, `pwa-e2e`) se usan **dos modos de corte**: conmutación del navegador a modo sin conexión (que sí genera los eventos) y corte por `tc`. Los resultados de cada modo se reportan por separado.

```bash
# Ejemplo ilustrativo de perfil P4 (retardo, jitter, pérdida y tasa)
tc qdisc replace dev "$IFACE" root handle 1:0 netem delay 500ms 100ms loss 3%
tc qdisc replace dev "$IFACE" parent 1:1 handle 10: tbf rate 512kbit burst 4kb latency 400ms

# Ciclo de corte del perfil P3 (se alterna cada 30 s / 60 s)
tc qdisc change dev "$IFACE" root handle 1:0 netem loss 100%   # corte
tc qdisc change dev "$IFACE" root handle 1:0 netem loss 0%     # restablecimiento

# Retirada
tc qdisc del dev "$IFACE" root
```

### 3.2.6. Hardware y condiciones de infraestructura

- **Una sola máquina física dedicada** a las pruebas, con las mismas condiciones para AP y AR. Se registran modelo de CPU, núcleos, RAM, almacenamiento (tipo de disco), SO, kernel y versiones de Docker y Compose.
- **Límites idénticos por contenedor** (valores provisionales: 2 CPU y 1 GB de RAM para la API; 2 CPU y 1 GB para la base de datos). El límite de memoria es superior a la meta de 512 MB de la Fase 1 para que esta pueda medirse sin truncar el consumo.
- **Aislamiento de CPU**: generador de carga, navegador automatizado, monitorización y componentes bajo prueba se fijan a conjuntos de núcleos distintos (`cpuset`) para que el generador no compita con el sistema evaluado.
- **Gobernador de CPU** en modo de rendimiento y sin otras cargas en el equipo; se registra la temperatura o la frecuencia si el equipo lo permite.
- **Imágenes** fijadas por *digest*; versiones de CouchDB, PostgreSQL, Rust, Node.js, k6 y del navegador automatizado registradas, así como el commit del sistema existente.

### 3.2.7. Definiciones operativas de las métricas y recolección de datos

**M1. Rendimiento de procesamiento.**
- *Throughput:* *T = N/t*. *N* es el número de solicitudes de reserva con respuesta exitosa (código 2xx) durante la ventana de medición estable (excluyendo el calentamiento) y *t* la duración de esa ventana.
- *Tiempo de procesamiento de solicitudes:* tiempo desde el envío de la solicitud hasta la recepción completa de la respuesta, medido en el generador de carga. Se reportan p50, p95 y p99 **por operación** (consulta de alojamientos, registro de reserva, actualización) y por nivel de carga.
- Ambos se miden en el cliente de carga y se contrastan con el conteo registrado por el servidor.

**M2. Tiempo de recuperación y procesamiento de pendientes (*Ls = tf − tr*).** *tr* es el instante en que se restablece la conectividad, registrado por el script de red (o por la conmutación del navegador a modo con conexión); *tf* es el instante en que un **observador independiente** comprueba que todas las solicitudes del lote están persistidas en el servidor. El observador consulta el servidor a intervalos fijos (provisional: 100 ms), por lo que la resolución de *Ls* es de ese orden y se declara. Se reporta además el **throughput de sincronización**: solicitudes del lote procesadas por segundo entre *tr* y *tf*.

**M3. Solicitudes exitosas y fallidas.**
- *Tasa de éxito de solicitudes:* proporción de solicitudes enviadas que obtienen respuesta 2xx. Las respuestas se clasifican en: éxito, **rechazo de negocio** (por ejemplo, cupo agotado, que no es un fallo), **error de red o expiración**, **error 5xx** y **otro error 4xx**.
- *Tasa de errores de sincronización (*TE = E/S × 100*):* *S* es el número de solicitudes del lote que el cliente generó. Una solicitud cuenta como **error (*E*)** si ocurre **al menos una** de estas situaciones al terminar la ventana de convergencia:
  1. **Pérdida**: la solicitud no está persistida en el servidor y el cliente la dio por entregada.
  2. **Duplicación**: está persistida más de una vez.
  3. **Fallo no recuperado**: el cliente la marca como fallida y no logra reenviarla.
  4. **Divergencia**: el contenido final en el servidor difiere del generado por el cliente (comparación por *hash*).
  5. **No convergida**: sigue en la cola del cliente al cierre de la ventana de convergencia.
- La **ventana de convergencia** es un parámetro que se fija en el piloto (provisional: 300 s tras *tr*), a partir del tiempo de vaciado observado, dado que la cola es secuencial. Las solicitudes «no convergidas» se reportan como categoría separada dentro de *E* para no confundir lentitud con pérdida.
- El mismo criterio se aplica a AP y AR.

**M4. Consumo de recursos.** RAM (RSS o uso de memoria del *cgroup*) y CPU de los contenedores de API y base de datos, muestreados cada 1 s con la misma herramienta para AP y AR, y resumidos por ejecución (media, p95 y máximo). Se separan API y base de datos para no atribuir a Rust el consumo de CouchDB o de PostgreSQL.

**M5. Comportamiento ante solicitudes duplicadas (escenario S5).**
- *Efectos persistidos por clave:* número de registros de reserva creados por cada clave de idempotencia distinta; el valor correcto es 1.
- *Tasa de duplicación:* proporción de claves con más de un efecto persistido.
- *Consistencia de la respuesta:* en la repetición de una clave ya procesada, comprobación de que el código y el cuerpo de la respuesta coinciden con los de la primera, según el contrato `[VERIFICAR]`.
- *Costo de la repetición:* tiempo de procesamiento de la solicitud repetida frente al de la original.
- En el envío concurrente de la misma clave, se registra cuántas solicitudes terminan en éxito, cuántas en rechazo y cuántos efectos quedan persistidos.

**Integridad de cupos (escenario S4).** *Sobreventa* = reservas confirmadas − cupo del recurso (debe ser ≤ 0). Se registran además los rechazos de negocio y las respuestas 409 que el contrato exponga.

**Comportamiento bajo distintos niveles de concurrencia.** Se reportan *T*, los percentiles de tiempo de procesamiento y la tasa de éxito para L1, L2 y L3. No se fija un «punto de saturación» con un umbral predefinido hasta contar con los datos del piloto; si se define, el criterio se registra antes del experimento definitivo.

**Oráculo de verdad de referencia.** Cada solicitud generada por el cliente de prueba lleva un identificador único (UUID) y se registra en un archivo local *antes* de enviarse. Al final de la ejecución, un proceso independiente compara ese registro con el estado del servidor (CouchDB o PostgreSQL). Así, pérdidas y duplicados se detectan sin depender de la telemetría de la arquitectura evaluada. Las consultas del observador son de **solo lectura** y no alteran la base de datos.

**Resumen de recolección y cálculo.**

| Métrica | Fuente del dato | Cálculo | Salida |
|---|---|---|---|
| Throughput, tiempo de procesamiento | Registro del generador de carga (k6 o `queue-driver`) | *N/t*; percentiles por operación y nivel de carga | CSV/JSON por ejecución |
| *Ls*, throughput de sincronización | Script de red (*tr*), observador (*tf*) | *tf − tr*; solicitudes del lote / *Ls* | CSV/JSON por ejecución |
| Tasa de éxito, *TE* | Registro del cliente de prueba y oráculo | Clasificación por solicitud; *E/S × 100* | CSV/JSON por ejecución |
| Duplicados, sobreventa | Oráculo y consulta de solo lectura a la base de datos | Conteo de efectos por clave; confirmadas − cupo | CSV/JSON por ejecución |
| RAM y CPU | cAdvisor (misma herramienta en AP y AR) | Media, p95 y máximo por ejecución | Series de tiempo y resumen |

**Cómo se comparan los resultados.** Para cada métrica y escenario se calcula la diferencia AP − AR **por bloque** (observaciones pareadas) y se analiza con el plan de 3.2.10. Las comparaciones solo se hacen entre celdas de la misma condición (mismo perfil, carga y lote) y del mismo bloque.

### 3.2.8. Procedimiento de una ejecución

1. **Reinicio de estado:** `docker compose down -v` y arranque limpio; creación de una instancia de base de datos **nueva y aislada** para el experimento (nunca la base de desarrollo o producción del proyecto) y carga del conjunto de datos inicial sintético con la semilla del bloque, mediante la API pública del sistema o los procedimientos que el proyecto ya define `[VERIFICAR]`.
2. **Verificación de salud** (*healthchecks*) y del perfil de red.
3. **Calentamiento** (provisional: 60 s con carga baja), descartado del análisis.
4. **Ventana de medición** según el escenario.
5. **Conciliación:** comparación del registro del cliente con el estado del servidor.
6. **Exportación** de métricas, registros y manifiesto a la carpeta de resultados, con un archivo por ejecución.
7. **Enfriamiento** (pausa fija) antes de la siguiente ejecución.

**Criterios previos de invalidación (se definen antes de medir).** Una ejecución se descarta y se repite si: el generador de carga supera un umbral de uso de CPU, falla algún contenedor por causas ajenas al experimento, el perfil de red verificado se desvía de la tolerancia, o hay procesos externos que compiten por el equipo. Toda ejecución descartada se **registra con su motivo**; no se descartan ejecuciones por su resultado.

### 3.2.9. Control de sesgos y atribución de diferencias

| Riesgo | Medida |
|---|---|
| Sesgo por orden o deriva temporal | Orden aleatorio de celdas dentro de cada bloque; bloques completos sucesivos |
| Diferencias de datos o de carga entre arquitecturas | Misma semilla y mismo generador dentro de cada bloque; diseño pareado |
| Contrato HTTP no equivalente entre AP y AR | Especificación del contrato derivada del código; pruebas de aceptación S0 en el piloto; criterio de viabilidad de 3.1.2 |
| Efectos de arranque en frío, JIT o caché | Reinicio limpio por ejecución y calentamiento descartado; ventana de medición estable (Georges et al., 2007) |
| Configuración o compilación asimétrica | Rust en modo *release* y Node.js en modo producción; mismos límites de recursos; durabilidad en disco equivalente |
| Optimización desigual de ambas implementaciones | Regla escrita y común: configuración por defecto documentada más un ajuste limitado y simétrico (tamaño de *pool* de conexiones y número de hilos), con registro de cada cambio. AP se evalúa **sin ajustes que impliquen modificar el sistema**; el ajuste simétrico se hace solo mediante parámetros de ejecución ya admitidos por el sistema `[VERIFICAR]`. Revisión cruzada del código de AR por un integrante distinto del que lo implementó |
| Sesgo del montaje experimental (por ejemplo, el orden de enlace del software o variables del entorno) | Entorno idéntico y versionado en un repositorio; reproducción en una segunda máquina cuando sea posible (Mytkowicz et al., 2009) |
| Generador de carga como cuello de botella | Aislamiento de CPU y comprobación del uso del generador en cada ejecución |
| Controlador de cliente que no reproduce al cliente real | Prueba de fidelidad con navegador real (3.3.1) |
| Resultados no auditables | Oráculo independiente de verdad de referencia y conservación de datos crudos |
| Flexibilidad analítica | Plan de análisis fijado y versionado antes del experimento definitivo (3.2.10) |

**Atribución.** Dado que la carga, los datos, el hardware, los límites de recursos y la red son idénticos y el orden está aleatorizado, las diferencias sistemáticas observadas pueden atribuirse razonablemente a la **pila del servidor evaluada en su conjunto**, siempre que la paridad de contrato se haya comprobado. Con este diseño no es posible, por sí solo, aislar la contribución de Rust, de CouchDB o del mecanismo de idempotencia y arbitraje. Para ello se contempla la variante opcional **AR-Rust** (Rust con PostgreSQL), que permitiría estimar por separado el efecto del lenguaje y el del motor. Si no se ejecuta, las conclusiones se limitarán al nivel de pila completa.

**Amenazas a la validez** (clasificación de Wohlin et al., 2012):

| Tipo | Amenaza principal | Tratamiento |
|---|---|---|
| Interna | Implementaciones de calidad desigual (AR se construye ad hoc) | Reglas simétricas de ajuste, pruebas de aceptación y revisión cruzada |
| De constructo | Red emulada y cliente de prueba en lugar de dispositivos y redes reales | Declarar que los resultados describen el laboratorio, no el campo (Fase 1, nota metodológica); prueba de fidelidad con la PWA real |
| Externa | Un solo equipo, datos sintéticos y un dominio concreto | No generalizar fuera del alcance; describir el entorno con detalle |
| De conclusión | Pocas repeticiones, varianza elevada, múltiples comparaciones, efecto de suelo | Análisis de potencia con el piloto, corrección de Holm y reporte de intervalos de confianza |

### 3.2.10. Plan de análisis estadístico

El plan se redacta y versiona **antes** de ejecutar el experimento definitivo.

1. **Unidad de análisis:** la ejecución (una observación por celda y bloque). Para la tasa de errores se usa la **tasa por ejecución**, no los conteos agregados, que ocultarían la variabilidad entre ejecuciones.
2. **Descripción:** media, mediana, desviación estándar, rango intercuartílico y mínimo-máximo por celda.
3. **Comparación pareada** AP–AR por bloque. Se evalúa la normalidad de las diferencias (Shapiro-Wilk). Si se cumple, prueba *t* pareada; si no, prueba de rangos con signo de Wilcoxon.
4. **Tamaño del efecto:** diferencia media con intervalo de confianza del 95 % por *bootstrap* (Efron y Tibshirani, 1993) y delta de Cliff como medida ordinal (Cliff, 1993). La mejora porcentual del throughput usa la fórmula de la Fase 1: *MT = (Tp − Tm)/Tm × 100*.
5. **Corrección por comparaciones múltiples:** método de Holm (1979) sobre las pruebas de cada familia de métricas. El nivel de significación es α = 0,05.
6. **Casos con efecto de suelo:** si en un escenario la tasa de errores es cero en ambas arquitecturas (por ejemplo, en P0), no hay varianza que contrastar; se reporta de forma descriptiva y no se fuerza una prueba. Si esto ocurre en todos los perfiles evaluados, H-E no podrá rechazarse y la conclusión global será parcial.
7. **Metas de la Fase 1 (sección 4.3):** se evalúan **por separado** como cumplimiento descriptivo (por ejemplo, p95 < 500 ms, RAM < 512 MB). Son metas iniciales propuestas, no umbrales derivados de la literatura, y no sustituyen a las pruebas de hipótesis.
8. **Criterios de corrección (S4 y S5):** se reportan como conteos por ejecución, sin prueba estadística.
9. **Reporte:** se informan todas las pruebas realizadas, incluidas las no significativas. Los análisis no previstos se rotulan como **exploratorios**.

El análisis se realiza fuera del sistema evaluado, con un entorno de análisis estadístico que se versiona junto con los datos (por ejemplo, Python con pandas y SciPy).

### 3.2.11. Limitaciones metodológicas

1. **Comparación a nivel de pila completa:** no se aísla el efecto de Rust, Axum, CouchDB o del mecanismo de idempotencia por separado (salvo que se ejecute AR-Rust).
2. **AR es una construcción propia y reciente**, sin la madurez ni el ajuste de un sistema en uso; su calidad condiciona la validez de la comparación.
3. **Dependencia del contrato HTTP:** si no se logra la paridad sin modificar el cliente, la comparación se restringe o se descarta (3.1.2).
4. **El controlador de cliente no es el cliente real.** Reproduce el comportamiento de la cola según la lectura del código; su fidelidad se comprueba solo en un subconjunto de pruebas con la PWA real.
5. **Cola secuencial:** el tiempo de vaciado depende del tiempo de ida y vuelta de la red; por ello *Ls* mide en conjunto la red, la cola del cliente y el servidor, y no el servidor aislado.
6. **Red emulada y datos sintéticos** en una sola máquina; no equivalen a mediciones en campo ni a dispositivos móviles reales (Fase 1, nota metodológica).
7. **Almacenamiento local del navegador:** los navegadores pueden limitar o desalojar IndexedDB (Fase 2, sección 2.3.4); el laboratorio con navegador automatizado no reproduce esas condiciones.
8. **Ausencia de TLS** en el laboratorio (3.4.3): el costo del cifrado en tránsito no está cubierto.
9. **Efecto de suelo:** si la idempotencia evita todos los errores en ambas arquitecturas, el diseño tendrá poca capacidad para distinguirlas en *TE*.
10. **Un solo equipo físico** y un número acotado de repeticiones.

---

## 3.3. Entorno experimental reproducible

Todo el entorno de esta sección **debe construirse**; no existe todavía. Reside en un repositorio experimental separado que referencia el código del sistema existente en una versión fijada y de solo lectura.

### 3.3.1. Componentes y funciones

| Componente | Tecnología | Función | Arquitectura | Estado |
|---|---|---|---|---|
| `couchdb` | Apache CouchDB | Base de datos del sistema existente (instancia aislada del experimento) | AP | Tecnología existente; instancia nueva |
| `api-rust` | Rust con Axum, construida desde el código existente | API REST del sistema existente | AP | Existe; sin modificar |
| `pwa-static` | Servidor de archivos estáticos con la PWA compilada con Vite desde el código existente | Entrega la PWA real al navegador automatizado | AP y AR | Existe el código; el servidor y el empaquetado se definen en el repositorio experimental |
| `postgres` | PostgreSQL | Base relacional centralizada | AR | **Por construir** |
| `api-baseline` | Node.js/TypeScript (monolito) | API que implementa el contrato del sistema existente sobre PostgreSQL | AR | **Por construir** |
| `queue-driver` | Node.js/TypeScript | Reproduce el comportamiento de la cola (secuencial, idempotente, con reintentos) para los escenarios S2, S3 y S5, y registra el oráculo | AP y AR | **Por construir**; no es el cliente real |
| `pwa-e2e` | Navegador automatizado con Playwright (Playwright, s. f.) | Ejecuta la PWA real, genera solicitudes sin conexión y verifica el reenvío; sirve para la **prueba de fidelidad** del `queue-driver` | AP y AR | **Por construir** (guiones de prueba) |
| `k6` | k6 (Grafana Labs, s. f.) | Generación de carga HTTP de los escenarios S1 y S4 | AP y AR | Herramienta existente; scripts por construir |
| `netem-*` | Contenedores auxiliares con `tc` | Aplican y retiran los perfiles de red P0–P4 y registran *tr* | AP y AR | **Por construir** |
| `observer` | Script de solo lectura | Consulta el servidor para determinar *tf* y para conciliar | AP y AR | **Por construir** |
| `prometheus`, `cadvisor` (y `grafana`, opcional) | Prometheus, cAdvisor (Google, s. f.), Grafana | Recolección de CPU y RAM de los contenedores | AP y AR | Herramientas existentes; configuración por construir |
| `orchestrator` | Guion de orquestación (shell o Node.js) | Barajado con semilla, ejecución de celdas, reinicio de estado, verificación y exportación | AP y AR | **Por construir** |

**Dos niveles de cliente de prueba y su justificación.** El cliente real es una PWA que se ejecuta en un navegador; automatizar cientos de navegadores concurrentes no es viable en un equipo común. Por eso el diseño usa dos niveles:

- **Nivel B (principal): `queue-driver` y `k6`.** Reproducen a nivel HTTP el comportamiento observable de la cola. Permiten niveles de concurrencia altos y mediciones precisas, a costa de no ser el cliente real. Su comportamiento (orden secuencial, política de reintentos, uso de la clave de idempotencia) se deriva de la lectura del código `[VERIFICAR]`.
- **Nivel A (validación de fidelidad): `pwa-e2e`.** Ejecuta la PWA real con pocos clientes (provisional: de 5 a 20 contextos de navegador) en un subconjunto de escenarios (S3 y S5). Su finalidad es comprobar que el Nivel B reproduce el mismo comportamiento: mismas solicitudes, mismo orden y resultados equivalentes. Si ambos difieren de forma relevante, se reporta y se limita la interpretación del Nivel B.

La interacción con la interfaz de la PWA se define leyendo la interfaz existente; no se supone su estructura.

**Elección del generador de carga.** Se utiliza **k6** como herramienta de carga HTTP por ser scriptable y de bajo consumo. **JMeter se descarta** en este diseño para no duplicar herramientas ni introducir diferencias entre generadores; la elección debe registrarse. Los escenarios con cola, cortes y oráculo (S2, S3, S5) los ejecuta `queue-driver`, porque requieren reenvío de lotes acumulados y registro previo de cada solicitud.

**Mecanismos de arbitraje del servidor (descripción conceptual).** Estos mecanismos se describen para interpretar los resultados, no para modificar el sistema:

- **AP:** el backend en Rust escribe en CouchDB, cuyo control de concurrencia es optimista mediante revisiones (`_rev`), con rechazo de escrituras sobre una revisión desactualizada (respuesta 409) (Apache CouchDB, s. f.-a; Kung y Robinson, 1981). La forma concreta en que el código usa este mecanismo para los cupos y la idempotencia es `[VERIFICAR]`.
- **AR (por construir):** el backend en Node.js registra la clave de idempotencia con una restricción de unicidad y arbitra los cupos mediante una transacción con bloqueo del recurso o control de versión, con semántica equivalente a la de AP, según los mecanismos descritos en la Fase 1 (sección 1.2.2.2). La equivalencia se comprueba con S0, S4 y S5.

**Monitorización.** Para que la comparación no dependa de instrumentación asimétrica, **las métricas de CPU y RAM de ambos sistemas se toman con la misma herramienta externa (cAdvisor)**, y las métricas internas de cada motor se usan solo como complemento.

### 3.3.2. Diagrama del entorno

```mermaid
flowchart LR
    subgraph ORQ["Control del experimento (por construir)"]
        ORC["orchestrator<br/>semillas, orden, reinicio"]
        NET["netem sidecars<br/>tc netem + tbf"]
    end

    subgraph CLI["Red cliente-servidor degradable"]
        DRV["queue-driver<br/>Node.js/TypeScript<br/>S2, S3, S5"]
        K6["k6<br/>S1 y S4"]
        E2E["pwa-e2e<br/>Playwright + PWA real<br/>fidelidad"]
    end

    subgraph AP["AP: sistema existente"]
        RUST["API Rust + Axum"]
        COUCH[("Apache CouchDB")]
    end

    subgraph AR["AR: referencia por construir"]
        NODE["api-baseline<br/>Node.js/TypeScript"]
        PG[("PostgreSQL")]
    end

    subgraph OBS["Observabilidad y datos"]
        OBSV["observer<br/>solo lectura"]
        CAD["cAdvisor"]
        PROM["Prometheus"]
        RES[("Resultados<br/>CSV/JSON + manifiesto")]
    end

    ORC --> DRV
    ORC --> K6
    ORC --> E2E
    ORC --> NET
    NET -. "perfiles P0-P4" .-> CLI

    DRV -- "HTTP/REST" --> RUST
    K6 -- "HTTP/REST" --> RUST
    E2E -- "HTTP/REST" --> RUST
    RUST -- "HTTP/JSON" --> COUCH

    DRV -- "HTTP/REST" --> NODE
    K6 -- "HTTP/REST" --> NODE
    E2E -- "HTTP/REST" --> NODE
    NODE -- "SQL" --> PG

    OBSV -. "lectura" .-> COUCH
    OBSV -. "lectura" .-> PG
    CAD --> PROM --> RES
    DRV --> RES
    K6 --> RES
    OBSV --> RES
```

> Solo una de las dos arquitecturas (AP o AR) está activa en cada ejecución, mediante los perfiles de Compose. Los componentes de observabilidad miden ambas con el mismo procedimiento. No existe replicación entre el cliente y CouchDB: el cliente solo se comunica con la API por HTTP.

### 3.3.3. Redes y perfiles de Docker Compose

| Red | Conecta | Degradación |
|---|---|---|
| `edge_net` | Clientes de prueba, `pwa-static` y APIs | **Sí** (perfiles P0–P4) |
| `data_net` | API ↔ base de datos | No |
| `obs_net` | Prometheus, cAdvisor, Grafana | No |

Se usan **perfiles de Compose** (Docker, s. f.) (`proposed`, `baseline`, `load`, `e2e`, `observability`, `netem`) para levantar solo los servicios necesarios por ejecución. Los puertos de las bases de datos no se publican en `edge_net`.

### 3.3.4. Esquema ilustrativo de `docker-compose.yml`

> Es un esquema de diseño, no un archivo ejecutado ni completo. Los valores de recursos son provisionales, las imágenes deben fijarse por *digest* y las rutas `<...>` dependen de la estructura real del repositorio. Los servicios de AR, los clientes de prueba y los sidecars de red **no existen todavía**.

```yaml
name: raices-sv-experimento

x-limits: &limits            # mismos límites para componentes equivalentes
  cpus: "2.0"
  mem_limit: 1g

services:
  couchdb:
    profiles: [proposed]
    image: apache/couchdb@sha256:<DIGEST>
    env_file: .env                      # credenciales fuera del repositorio
    <<: *limits
    cpuset: "2-3"
    networks: [data_net]
    volumes: [couchdb_data:/opt/couchdb/data]
    healthcheck:
      test: ["CMD", "curl", "-fs", "http://localhost:5984/_up"]
      interval: 5s
      retries: 20

  api-rust:
    profiles: [proposed]
    build: { context: <ruta al código existente, commit fijado, solo lectura> }
    env_file: .env
    <<: *limits
    cpuset: "0-1"
    depends_on: { couchdb: { condition: service_healthy } }
    networks: [data_net, edge_net]

  postgres:                              # AR: por construir
    profiles: [baseline]
    image: postgres@sha256:<DIGEST>
    env_file: .env
    <<: *limits
    cpuset: "2-3"
    networks: [data_net]
    volumes: [pg_data:/var/lib/postgresql/data]

  api-baseline:                          # AR: por construir
    profiles: [baseline]
    build: { context: ./node-api }       # NODE_ENV=production
    env_file: .env
    <<: *limits
    cpuset: "0-1"
    depends_on: [postgres]
    networks: [data_net, edge_net]

  queue-driver:                          # por construir
    profiles: [proposed, baseline]
    build: { context: ./queue-driver }
    env_file: .env
    cpuset: "4-5"
    networks: [edge_net]
    volumes: [results:/results]

  k6:
    profiles: [load]
    image: grafana/k6@sha256:<DIGEST>
    cpuset: "6"
    networks: [edge_net]
    volumes: [./k6:/scripts:ro, results:/results]

  netem-client:                          # por construir
    profiles: [netem]
    build: { context: ./netem }          # imagen con iproute2
    cap_add: [NET_ADMIN]
    network_mode: "service:queue-driver" # comparte el espacio de red del cliente

  cadvisor:
    profiles: [observability]
    image: gcr.io/cadvisor/cadvisor@sha256:<DIGEST>
    cpuset: "7"
    networks: [obs_net]

  prometheus:
    profiles: [observability]
    image: prom/prometheus@sha256:<DIGEST>
    networks: [obs_net]

networks:
  edge_net: {}
  data_net: { internal: true }
  obs_net: {}

volumes: { couchdb_data: {}, pg_data: {}, results: {} }
```

El sidecar equivalente del lado del servidor (`netem-server`, con `network_mode` apuntando a la API) completa la simetría descrita en 3.2.5. La interfaz sobre la que actúa `tc` se identifica con un guion que resuelve el dispositivo conectado a `edge_net`, de modo que el tráfico de `data_net` no se degrade. Los servicios `pwa-static` y `pwa-e2e` se añaden de forma análoga. Los núcleos asignados (`cpuset`) deben ajustarse al hardware real.

### 3.3.5. Paquete de reproducibilidad

Para que otra persona pueda repetir el experimento, el repositorio experimental contendrá:

| Elemento | Contenido |
|---|---|
| `docker-compose.yml`, `.env.example` | Entorno completo y plantilla de variables sin valores reales |
| `Dockerfile` de cada servicio experimental | Con versiones fijadas |
| `contract/` | Especificación del contrato observable del sistema existente y pruebas de aceptación S0 |
| `scripts/` | Generador sintético con semilla, orquestador, perfiles de `tc`, scripts de k6, `queue-driver`, observador, conciliación y exportación |
| `e2e/` | Guiones de Playwright de la prueba de fidelidad |
| `analysis/` | Plan de análisis y código estadístico |
| `manifest.json` por ejecución | Semillas, orden de celdas, perfil de red verificado, commit del sistema, *digests* de imágenes, hardware, kernel, versiones y marcas de tiempo |
| `results/` | Datos crudos y procesados, incluidas las ejecuciones descartadas y su motivo |
| `README.md` | Instrucciones paso a paso (por ejemplo, un comando para el piloto y otro para el experimento completo) |

---

## 3.4. Consideraciones éticas y de seguridad

Esta fase amplía la sección 3.4 de la Fase 1 con medidas operativas. El experimento **no involucra personas ni datos reales de terceros**.

### 3.4.1. Datos sintéticos o anonimizados

- **Únicamente datos sintéticos** generados con semilla: negocios, alojamientos, experiencias, turistas y reservas ficticios.
- Los correos usan dominios reservados para pruebas (por ejemplo, `example.test`) y los nombres no corresponden a personas reales; no se usa información personal real de turistas ni propietarios.
- Si se quisiera usar algún dato real del contexto salvadoreño (descripciones de rutas, precios de referencia), se incluirá solo información pública y no personal.
- No se manejan datos de tarjetas: el pago se delega a la pasarela, como establece la Fase 1, y en el laboratorio se simula con un resultado ficticio, si el flujo de reserva lo requiere `[VERIFICAR]`.
- El experimento usa **instancias nuevas y aisladas** de las bases de datos; nunca se conecta a datos reales del proyecto.

### 3.4.2. Protección de credenciales

- Las credenciales y secretos se gestionan con variables de entorno o mecanismos de secretos de Docker. **No se incluyen en el código ni en el repositorio**; este contiene solo `.env.example`.
- Los archivos `.env` se excluyen del control de versiones (`.gitignore`).
- Se emplean credenciales **distintas por servicio** y de uso exclusivo del laboratorio, que se rotan al terminar el experimento.
- Los registros y los resultados exportados se revisan para comprobar que no contienen secretos antes de compartirlos.
- Los puertos de las bases de datos no se publican en el anfitrión salvo necesidad de diagnóstico.

### 3.4.3. Control de acceso y cifrado en tránsito

CouchDB permite controlar el acceso mediante usuarios, roles y el documento de seguridad `_security` de cada base de datos (Apache CouchDB, s. f.-b, s. f.-c). En este experimento **se usa la configuración de seguridad que el sistema existente ya define**, sin alterarla `[VERIFICAR]`; las credenciales del laboratorio son exclusivas del experimento.

**Condición de equivalencia.** Si la API del sistema exige autenticación, AR deberá exigir una autenticación equivalente, y la medición del rendimiento se hará con las mismas reglas de acceso activadas en ambas arquitecturas, ya que la autenticación y las validaciones afectan al rendimiento.

**Limitación declarada.** El control de acceso nativo de CouchDB opera principalmente **a nivel de base de datos**, no de documento individual. El aislamiento entre negocios o usuarios depende del diseño del sistema (bases separadas o una capa de acceso en la API), que no se modifica ni se evalúa en este estudio.

**Decisión sobre cifrado en tránsito.** En el laboratorio, la comunicación se realiza dentro de redes Docker aisladas y **sin TLS en ambas arquitecturas**, para no introducir asimetrías en la medición. Esta decisión se documenta como limitación: en producción el tráfico debe ir cifrado, y su costo no está cubierto por este diseño.

### 3.4.4. Protección de los datos almacenados localmente

- IndexedDB no cifra el contenido por sí mismo (Fase 2, sección 2.2.6). **No se asume** que el cliente existente cifre los datos locales; este punto se verifica en el código (3.0.2). Si no lo hace, se declara como limitación del sistema y como riesgo para una eventual puesta en producción, sin modificarlo.
- En el laboratorio se usan solo datos sintéticos, por lo que no hay información personal real almacenada en los navegadores automatizados.
- Los perfiles, el almacenamiento local y los volúmenes del navegador automatizado se destruyen al finalizar cada ejecución.

### 3.4.5. Manejo responsable de la información

- Los datos crudos se almacenan en un único repositorio de resultados con acceso limitado al equipo y al docente.
- Los volúmenes y contenedores del experimento se destruyen al terminar, y se conserva solo lo necesario para la reproducibilidad.
- En una eventual puesta en producción, se verificará la normativa salvadoreña vigente sobre protección de datos personales y comercio electrónico; este experimento, al no tratar datos personales reales, no la activa.
- Se respeta el uso de software libre y se cita la documentación y las fuentes utilizadas.

### 3.4.6. Presentación transparente de resultados

1. **Se reportan todos los resultados**, incluidos los desfavorables: si AR supera a AP en alguna métrica o perfil, o si la H0 no se rechaza, se informa con el mismo detalle.
2. **Se publican los datos crudos, el manifiesto y los scripts**, junto con las ejecuciones descartadas y el motivo de cada descarte.
3. **Se distingue entre análisis confirmatorio y exploratorio**, de acuerdo con el plan previamente fijado.
4. **Se declaran las metas no alcanzadas** de la Fase 1 (sección 4.3) con los datos obtenidos.
5. **No se presentan resultados de laboratorio como mediciones de campo**; la nota metodológica de la Fase 1 sobre la naturaleza simulada de los escenarios se mantiene.
6. **Se enuncian las limitaciones** de 3.2.11: un solo equipo, datos sintéticos, red emulada, cliente de prueba, referencia construida ad hoc y comparación a nivel de pila completa.
7. **Los defectos hallados** en AP o AR (por ejemplo, duplicados o sobreventa) se reportan sin atribuirlos a la tecnología en general.
8. **Los cambios respecto de este diseño** (parámetros ajustados tras el piloto, variantes añadidas o suprimidas, marcadores `[VERIFICAR]` resueltos) se documentan con fecha y justificación.

---

## Síntesis metodológica

| Elemento | Decisión |
|---|---|
| Tipo de estudio | Experimento controlado comparativo, por bloques aleatorizados y pareado |
| Sistema evaluado | AP: sistema existente (PWA con IndexedDB y cola HTTP idempotente, API Rust/Axum, CouchDB), sin modificar |
| Referencia | AR: Node.js/TypeScript con PostgreSQL, **por construir** en un repositorio experimental, con el mismo contrato HTTP; AR-Rust opcional |
| Condición de comparabilidad | Paridad de contrato comprobada en el piloto (S0); si no es posible sin tocar el cliente, evaluación descriptiva de AP |
| Métricas principales | Throughput y tiempo de procesamiento, tiempo de recuperación de pendientes, tasa de éxito y de errores de sincronización, duplicados y consumo de recursos |
| Escenarios | S0 paridad · S1 carga estable · S2 pendientes bajo red degradada · S3 interrupción y recuperación · S4 cupo limitado · S5 duplicados |
| Clientes de prueba | Nivel B (`queue-driver`, k6) para carga; Nivel A (Playwright con la PWA real) para validar fidelidad |
| Control de red | Linux `tc` (netem y tbf), simétrico, perfiles P0–P4; dos modos de corte para pruebas con navegador |
| Entorno | Docker Compose con perfiles, límites idénticos, imágenes por *digest*, k6 y cAdvisor/Prometheus |
| Análisis | Pruebas pareadas, tamaños de efecto con IC del 95 %, corrección de Holm y regla de unión-intersección para H-T y H-E |
| Pendiente antes del experimento definitivo | Verificación del código (3.0.2), contrato y pruebas de paridad, construcción de AR y del entorno, piloto (5 bloques), ajuste de parámetros y análisis de potencia |

---

## Referencias

Apache CouchDB. (s. f.-a). *Documents*. Apache Software Foundation. https://docs.couchdb.org/en/stable/api/document/common.html

Apache CouchDB. (s. f.-b). *Security*. Apache Software Foundation. https://docs.couchdb.org/en/stable/intro/security.html

Apache CouchDB. (s. f.-c). */db/_security*. Apache Software Foundation. https://docs.couchdb.org/en/stable/api/database/security.html

Berger, R. L., y Hsu, J. C. (1996). Bioequivalence trials, intersection-union tests and equivalence confidence sets. *Statistical Science, 11*(4), 283–319. https://doi.org/10.1214/ss/1032280304

Cliff, N. (1993). Dominance statistics: Ordinal analyses to answer ordinal questions. *Psychological Bulletin, 114*(3), 494–509. https://doi.org/10.1037/0033-2909.114.3.494

Docker. (s. f.). *Docker Compose*. https://docs.docker.com/compose/

Efron, B., y Tibshirani, R. J. (1993). *An introduction to the bootstrap*. Chapman & Hall.

Georges, A., Buytaert, D., y Eeckhout, L. (2007). Statistically rigorous Java performance evaluation. En *Proceedings of the 22nd Annual ACM SIGPLAN Conference on Object-Oriented Programming, Systems, Languages, and Applications (OOPSLA '07)* (pp. 57–76). ACM. https://doi.org/10.1145/1297027.1297033

Google. (s. f.). *cAdvisor* [Software]. GitHub. https://github.com/google/cadvisor

Grafana Labs. (s. f.). *Grafana k6 documentation*. https://grafana.com/docs/k6/latest/

Holm, S. (1979). A simple sequentially rejective multiple test procedure. *Scandinavian Journal of Statistics, 6*(2), 65–70.

Kalibera, T., y Jones, R. (2013). Rigorous benchmarking in reasonable time. En *Proceedings of the 2013 International Symposium on Memory Management (ISMM '13)* (pp. 63–74). ACM. https://doi.org/10.1145/2491894.2464160

Kung, H. T., y Robinson, J. T. (1981). On optimistic methods for concurrency control. *ACM Transactions on Database Systems, 6*(2), 213–226. https://doi.org/10.1145/319566.319567

Mytkowicz, T., Diwan, A., Hauswirth, M., y Sweeney, P. F. (2009). Producing wrong data without doing anything obviously wrong! En *Proceedings of the 14th International Conference on Architectural Support for Programming Languages and Operating Systems (ASPLOS XIV)* (pp. 265–276). ACM. https://doi.org/10.1145/1508244.1508275

Playwright. (s. f.). *Playwright documentation*. Microsoft. https://playwright.dev/docs/intro

The Linux man-pages project. (s. f.). *tc-netem(8) — Network emulator*. https://man7.org/linux/man-pages/man8/tc-netem.8.html

Wohlin, C., Runeson, P., Höst, M., Ohlsson, M. C., Regnell, B., y Wesslén, A. (2012). *Experimentation in software engineering*. Springer. https://doi.org/10.1007/978-3-642-29044-2

> **Nota de verificación.** Antes de la entrega: (1) resolver todos los marcadores `[VERIFICAR]` contra el repositorio y actualizar las secciones 3.0 y 3.3.1 según lo que el código haga realmente; (2) confirmar en cada fuente los datos bibliográficos (DOI, volumen y páginas); (3) revisar la documentación vigente de CouchDB, k6, Playwright, Docker Compose y cAdvisor, cuyos parámetros y opciones pueden cambiar entre versiones.
