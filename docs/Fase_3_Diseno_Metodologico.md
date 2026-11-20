# Fase 3: Diseño Metodológico y Experimental

**Proyecto:** Plataforma de reservas y experiencias para micronegocios de ecoturismo local
**Asignatura:** Bases de Datos II — Universidad de El Salvador, Facultad Multidisciplinaria de Occidente
**Arquitectura evaluada (Fase 1):** backend exclusivo en Rust · Apache CouchDB · cliente web en TypeScript/Node.js · offline-first · Docker y Docker Compose

> **Alcance y estado.** Esta fase describe **cómo** se realizará la experimentación. No contiene resultados: ninguna prueba descrita aquí se ha ejecutado. Todos los valores numéricos (límites de recursos, perfiles de red, número de repeticiones, tamaños de lote) son **parámetros de diseño provisionales**, no mediciones ni estimaciones del comportamiento esperado, y se confirmarán o ajustarán en una prueba piloto antes del experimento definitivo.
>
> Las hipótesis de esta fase corresponden a la **pregunta técnica de la Fase 1 (sección 2)**. La hipótesis de ocupación de la sección 1.1 de la Fase 1 queda fuera de este diseño de laboratorio.

---

## 3.1. Formulación de hipótesis causales

### 3.1.1. Hipótesis generales

**Hipótesis nula (H0).** La arquitectura basada en Rust, Apache CouchDB y TypeScript/Node.js no presenta mejoras estadísticamente significativas en el rendimiento de procesamiento ni en la reducción de errores de sincronización frente a una arquitectura tradicional centralizada relacional.

**Hipótesis alternativa (H1).** La arquitectura basada en Rust, Apache CouchDB y TypeScript/Node.js presenta mejoras estadísticamente significativas en el rendimiento de procesamiento y en la reducción de errores de sincronización frente a una arquitectura tradicional centralizada relacional.

### 3.1.2. Definición de las arquitecturas comparadas

| Arquitectura | Código | Componentes |
|---|---|---|
| **Propuesta** | **AP** | API en Rust (Axum) · Apache CouchDB · cliente TypeScript/Node.js con base local PouchDB y replicación mediante el Couch Replication Protocol |
| **Referencia (tradicional centralizada relacional)** | **AR** | API monolítica en Node.js/TypeScript · PostgreSQL · mismo cliente TypeScript con cola local de operaciones pendientes, reintentos con *backoff* exponencial y cabecera `X-Idempotency-Key`, según la estrategia de tres capas de la Fase 1 (sección 1.2.2.1) |
| *Variante de control (opcional)* | *AR-Rust* | API en Rust · PostgreSQL. Se ejecuta solo si el tiempo lo permite, para separar el efecto del lenguaje del efecto del motor de datos (véase 3.2.9) |

**Decisiones de diseño que condicionan la validez:**

1. **AR no es un sistema «sin offline».** Si el cliente de AR careciera de persistencia local, la comparación de errores de sincronización sería trivialmente desfavorable para AR. Por eso AR incorpora la misma cola local con idempotencia descrita en la Fase 1, de modo que la comparación enfrenta dos estrategias de resiliencia y no la presencia frente a la ausencia de ella.
2. **La unidad de comparación es la arquitectura completa.** AP y AR difieren a la vez en lenguaje, base de datos y mecanismo de sincronización. Un efecto observado se atribuye al *conjunto* de la arquitectura, no a Rust ni a CouchDB por separado. Es una limitación explícita del diseño (véase 3.2.9).
3. **Cliente de simulación.** El cliente de simulación (Node.js/TypeScript) sustituye a los navegadores: la base local de AP se implementa con PouchDB, que usa el mismo protocolo de replicación que CouchDB. Es un sustituto de IndexedDB del dispositivo; la equivalencia debe confirmarse en el piloto y declararse como limitación.

### 3.1.3. Variables

| Tipo | Variable | Niveles / definición |
|---|---|---|
| **Independiente principal** | Arquitectura | AP, AR (y AR-Rust si se ejecuta la variante) |
| **Independiente secundaria (factores de escenario)** | Perfil de red | P0 estable · P1 ancho de banda limitado · P2 pérdida de paquetes · P3 interrupciones cíclicas · P4 compuesto «rural» (véase 3.2.5) |
| | Nivel de carga | L1 baja · L2 media · L3 alta (usuarios virtuales concurrentes, valores por fijar en el piloto) |
| | Tamaño del lote pendiente | B1 y B2 documentos acumulados sin conexión (provisional: 100 y 500) |
| **Dependiente (métricas principales)** | M1. Throughput transaccional (*T*) | Transacciones exitosas por segundo (fórmula de la Fase 1, sección 2.2.1) |
| | M2. Latencia de sincronización (*Ls*) | *Ls = tf − tr* (Fase 1, sección 2.2.1) |
| | M3. Tasa de errores de sincronización (*TE*) | *TE = E / S × 100* (Fase 1, sección 2.2.1), con la definición operativa de 3.2.7 |
| | M4. Consumo de recursos | Memoria RAM (MB) y CPU (%) de API y base de datos |
| **Dependiente (secundarias)** | Throughput de sincronización | Documentos sincronizados por segundo |
| | Latencia de respuesta HTTP | Percentiles p50, p95 y p99 por operación |
| | Integridad | Reservas duplicadas y reservas que exceden el cupo |
| | Conflictos de replicación | Conteo de revisiones en conflicto (solo AP) |
| **Controladas** | Hardware y sistema | Misma máquina física, mismo SO y kernel, misma versión de Docker |
| | Recursos por contenedor | Mismos límites de CPU y memoria para los componentes equivalentes |
| | Software | Imágenes fijadas por *digest*; compilación en modo *release* (Rust) y `NODE_ENV=production` (Node.js) |
| | Datos y carga | Mismo generador sintético, mismas semillas, misma mezcla de operaciones, mismo tamaño de documentos |
| | Durabilidad | Ambas bases con escritura durable en disco con la configuración por defecto de cada motor |
| | Cliente | Mismo módulo cliente (cola, cifrado de campos sensibles, política de reintentos) |
| | Procedimiento | Misma duración, calentamiento, reinicio del estado entre ejecuciones y frecuencia de muestreo |

### 3.1.4. Hipótesis operacionalizadas

La H0 y la H1 se descomponen en hipótesis estadísticas por métrica. Las dos primeras son las que formalizan el enunciado general; la tercera y la cuarta no presuponen un sentido del efecto.

| Código | Métrica | Escenario | H0 estadística | H1 estadística | Tipo |
|---|---|---|---|---|---|
| **H-T** | Throughput *T* | S1 | *T*AP ≤ *T*AR | *T*AP > *T*AR | Confirmatoria, unilateral |
| **H-E** | Tasa de errores *TE* | S2 y S3 | *TE*AP ≥ *TE*AR | *TE*AP < *TE*AR | Confirmatoria, unilateral |
| **H-L** | Latencia de sincronización *Ls* | S2 y S3 | *Ls*AP = *Ls*AR | *Ls*AP ≠ *Ls*AR | Principal, bilateral |
| **H-R** | RAM y CPU | S1 y S3 | Sin diferencia | Diferencia en algún sentido | Principal, bilateral |

**Regla de decisión global.** Se rechaza la H0 general **solo si** se rechazan simultáneamente H-T y H-E, cada una con α = 0,05. Se trata de una prueba de unión-intersección, que no exige corregir α por la conjunción (Berger y Hsu, 1996). Si solo una se cumple, la conclusión será parcial y se reportará como tal. La evaluación se hace **por perfil de red**, de modo que pueda haber mejora en unas condiciones y no en otras.

**Sentido de las hipótesis.** El sentido unilateral de H-T y H-E replica el enunciado de la Fase 1. No se afirma que se cumplirá: la Fase 2 (sección 2.3.4) advierte que, si el cuello de botella no está en el backend, la ventaja de Rust puede ser limitada. Un resultado desfavorable o nulo es un resultado válido (véase 3.4.6).

---

## 3.2. Diseño experimental y control de variables

### 3.2.1. Tipo de diseño

Experimento controlado de laboratorio, **comparativo y por bloques completos aleatorizados**:

- Cada **bloque** corresponde a una repetición completa de todas las celdas del experimento (arquitectura × escenario × condición).
- Dentro de cada bloque, el **orden de las celdas se aleatoriza**.
- AP y AR reciben **la misma semilla de datos y de carga** dentro de un bloque, lo que genera observaciones **pareadas** por bloque.

### 3.2.2. Escenarios y celdas

Para mantener el experimento ejecutable en equipos comunes (Fase 1, factibilidad), no se cruzan todos los factores. Se definen cuatro escenarios:

| Escenario | Propósito | Factores | Celdas por arquitectura | Métricas principales |
|---|---|---|---|---|
| **S1. Carga en red estable** | Capacidad de procesamiento y recursos | Perfil P0 × carga L1, L2, L3 | 3 | M1, M4, latencia p95 |
| **S2. Sincronización bajo red degradada** | Confiabilidad y latencia de sincronización | Perfiles P1–P4 × lote fijo (B1) | 4 | M2, M3, throughput de sincronización |
| **S3. Interrupción y recuperación** | Recuperación tras desconexión | Corte de 60 s (provisional) × B1, B2 | 2 | M2, M3, M4 |
| **S4. Reservas concurrentes sobre cupo limitado** | Integridad | P0, un recurso con cupo fijo y más solicitudes que plazas | 1 | Duplicados y sobreventa |

Con dos arquitecturas, el bloque contiene **20 celdas** (10 por arquitectura). Con *n* = 20 bloques, el experimento equivale a **400 ejecuciones**. Con una duración media provisional de unos 8 minutos por ejecución, incluyendo reinicio, la planificación arroja del orden de 50 horas de ejecución en total (estimación de planificación, no una medición), repartidas en varias sesiones.

### 3.2.3. Número de repeticiones

- **Piloto:** 5 bloques para depurar scripts, comprobar que la carga no satura al generador y estimar la varianza de cada métrica.
- **Experimento definitivo:** *n* = 20 bloques como valor inicial; se revisará con un análisis de potencia basado en la varianza del piloto y se fijará **antes** de iniciar el experimento. Los datos del piloto **no** se mezclan con los del experimento definitivo.
- La repetición se hace en dos niveles: ejecuciones independientes (arranque desde estado limpio) y, dentro de cada una, una ventana de medición con muestreo continuo. Esto responde a la recomendación de repetir en varios niveles en evaluaciones de rendimiento (Kalibera y Jones, 2013).

### 3.2.4. Aleatorización

1. Se genera una semilla maestra por bloque con un generador pseudoaleatorio con semilla registrada.
2. Con esa semilla se baraja el orden de las 20 celdas del bloque (algoritmo Fisher-Yates).
3. De la misma semilla se derivan las semillas de datos y de carga, idénticas para AP y AR dentro del bloque.
4. Las semillas y el orden se guardan en el manifiesto de ejecución antes de empezar.
5. El bloque *k + 1* no comienza hasta terminar el bloque *k*, de modo que cualquier deriva temporal del equipo (temperatura, caché del SO) afecta por igual a ambas arquitecturas.

La aleatorización del orden evita que una arquitectura siempre se ejecute «en frío» o «en caliente» y reduce el sesgo por orden y por deriva temporal.

### 3.2.5. Control de las condiciones de red con `tc`

Se usa **Linux Traffic Control con el disciplinador `netem`**, que emula retardo, jitter y pérdida, combinado con `tbf` para limitar ancho de banda (The Linux man-pages project, s. f.).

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
- **Aislamiento de CPU**: generador de carga, monitorización y componentes bajo prueba se fijan a conjuntos de núcleos distintos (`cpuset`) para que el generador no compita con el sistema evaluado.
- **Gobernador de CPU** en modo de rendimiento y sin otras cargas en el equipo; se registra la temperatura o la frecuencia si el equipo lo permite.
- **Imágenes** fijadas por *digest*; versiones de CouchDB, PostgreSQL, Rust, Node.js y k6 registradas.

### 3.2.7. Definiciones operativas de las métricas

**M1. Throughput (*T = N/t*).** *N* es el número de transacciones de reserva con respuesta exitosa durante la ventana de medición estable (excluyendo el calentamiento) y *t* la duración de esa ventana. Se mide en el generador de carga y se contrasta con el conteo del servidor.

**M2. Latencia de sincronización (*Ls = tf − tr*).** *tr* es el instante en que se restablece la conectividad, registrado por el script de red; *tf* es el instante en que un **observador independiente** comprueba que todas las operaciones del lote están persistidas en el servidor. El observador consulta el servidor a intervalos fijos (provisional: 100 ms), por lo que la resolución de *Ls* es de ese orden y se declara.

**M3. Tasa de errores de sincronización (*TE = E/S × 100*).** *S* es el número de operaciones del lote que el cliente generó. Una operación cuenta como **error (*E*)** si ocurre **al menos una** de estas situaciones al terminar la ventana de convergencia (provisional: 120 s tras *tr*):

1. **Pérdida**: la operación no está persistida en el servidor.
2. **Duplicación**: está persistida más de una vez.
3. **Fallo no recuperado**: el cliente la marca como fallida y no logra reenviarla.
4. **Divergencia**: el contenido final en servidor difiere del generado por el cliente (comparación por *hash*).

El mismo criterio se aplica a AP y AR. Un rechazo **de negocio** (por ejemplo, cupo agotado) **no** es un error de sincronización: se registra aparte como resultado de negocio.

**Oráculo de verdad de referencia.** Cada operación generada por el cliente simulado lleva un identificador único (UUID) y se registra en un archivo local *antes* de enviarse. Al final de la ejecución, un proceso independiente compara ese registro con el estado del servidor (CouchDB o PostgreSQL). Así, pérdidas y duplicados se detectan sin depender de la telemetría de la arquitectura evaluada.

**M4. Consumo de recursos.** RAM (RSS o uso de memoria del *cgroup*) y CPU de los contenedores de API y base de datos, muestreados cada 1 s con la misma herramienta para AP y AR, y resumidos por ejecución (media, p95 y máximo). Se separan API y base de datos para no atribuir a Rust el consumo de CouchDB o de PostgreSQL.

### 3.2.8. Procedimiento de una ejecución

1. **Reinicio de estado:** `docker compose down -v` y arranque limpio; restauración del conjunto de datos inicial con la semilla del bloque.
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
| Efectos de arranque en frío, JIT o caché | Reinicio limpio por ejecución y calentamiento descartado; ventana de medición estable (Georges et al., 2007) |
| Configuración o compilación asimétrica | Rust en modo *release* y Node.js en modo producción; mismos límites de recursos; durabilidad en disco equivalente |
| Optimización desigual de ambas implementaciones | Regla escrita y común: configuración por defecto documentada más un ajuste limitado y simétrico (tamaño de *pool* de conexiones y número de hilos), con registro de cada cambio; revisión cruzada del código de AR por un integrante distinto del que implementó AP |
| Sesgo del montaje experimental (por ejemplo, el orden de enlace del software o variables del entorno) | Entorno idéntico y versionado en un repositorio; reproducción en una segunda máquina cuando sea posible (Mytkowicz et al., 2009) |
| Generador de carga como cuello de botella | Aislamiento de CPU y comprobación del uso del generador en cada ejecución |
| Resultados no auditables | Oráculo independiente de verdad de referencia y conservación de datos crudos |
| Flexibilidad analítica | Plan de análisis fijado y versionado antes del experimento definitivo (3.2.10) |

**Atribución.** Dado que la carga, los datos, el hardware, los límites de recursos y la red son idénticos y el orden está aleatorizado, las diferencias sistemáticas observadas pueden atribuirse razonablemente a la **arquitectura evaluada en su conjunto**. Con este diseño no es posible, por sí solo, aislar la contribución de Rust, de CouchDB o del mecanismo de sincronización. Para ello se contempla la variante opcional **AR-Rust** (Rust con PostgreSQL), que permitiría estimar por separado el efecto del lenguaje y el del motor. Si no se ejecuta, las conclusiones se limitarán al nivel de arquitectura completa.

**Amenazas a la validez** (clasificación de Wohlin et al., 2012):

| Tipo | Amenaza principal | Tratamiento |
|---|---|---|
| Interna | Implementaciones de calidad desigual | Reglas simétricas de ajuste y revisión cruzada |
| De constructo | Simulación de red y cliente en lugar de dispositivos y redes reales | Declarar que los resultados describen el laboratorio, no el campo (Fase 1, nota metodológica) |
| Externa | Un solo equipo, datos sintéticos y un dominio concreto | No generalizar fuera del alcance; describir el entorno con detalle |
| De conclusión | Pocas repeticiones, varianza elevada, múltiples comparaciones | Análisis de potencia con el piloto, corrección de Holm y reporte de intervalos de confianza |

### 3.2.10. Plan de análisis estadístico

El plan se redacta y versiona **antes** de ejecutar el experimento definitivo.

1. **Unidad de análisis:** la ejecución (una observación por celda y bloque). Para la tasa de errores se usa la **tasa por ejecución**, no los conteos agregados, que ocultarían la variabilidad entre ejecuciones.
2. **Descripción:** media, mediana, desviación estándar, rango intercuartílico y mínimo-máximo por celda.
3. **Comparación pareada** AP–AR por bloque. Se evalúa la normalidad de las diferencias (Shapiro-Wilk). Si se cumple, prueba *t* pareada; si no, prueba de rangos con signo de Wilcoxon.
4. **Tamaño del efecto:** diferencia media con intervalo de confianza del 95 % por *bootstrap* (Efron y Tibshirani, 1993) y delta de Cliff como medida ordinal (Cliff, 1993). La mejora porcentual del throughput usa la fórmula de la Fase 1: *MT = (Tp − Tm)/Tm × 100*.
5. **Corrección por comparaciones múltiples:** método de Holm (1979) sobre las pruebas de cada familia de métricas. El nivel de significación es α = 0,05.
6. **Casos con efecto de suelo:** si en un escenario la tasa de errores es cero en ambas arquitecturas (por ejemplo, en P0), no hay varianza que contrastar; se reporta de forma descriptiva y no se fuerza una prueba.
7. **Metas de la Fase 1 (sección 4.3):** se evalúan **por separado** como cumplimiento descriptivo (por ejemplo, p95 < 500 ms, RAM < 512 MB). Son metas iniciales propuestas, no umbrales derivados de la literatura, y no sustituyen a las pruebas de hipótesis.
8. **Reporte:** se informan todas las pruebas realizadas, incluidas las no significativas. Los análisis no previstos se rotulan como **exploratorios**.

El análisis se realiza fuera del sistema evaluado, con un entorno de análisis estadístico que se versiona junto con los datos (por ejemplo, Python con pandas y SciPy).

---

## 3.3. Entorno experimental reproducible

### 3.3.1. Componentes y funciones

| Componente | Tecnología | Función | Arquitectura |
|---|---|---|---|
| `couchdb` | Apache CouchDB | Almacén documental central y extremo de replicación | AP |
| `api-rust` | Rust con **Axum** (sobre Tokio); cliente HTTP hacia CouchDB | API REST, reglas de negocio y validación de reservas; árbitro de cupos | AP |
| `postgres` | PostgreSQL | Base relacional centralizada | AR |
| `api-baseline` | Node.js/TypeScript (monolito) | API REST con transacciones sobre PostgreSQL e idempotencia | AR |
| `client-sim` | TypeScript/Node.js; base local PouchDB en AP y cola local en AR | Simula dispositivos con persistencia local, conectividad variable y sincronización; registra el oráculo de operaciones | AP y AR |
| `k6` | k6 | Generación de carga HTTP del escenario S1 y de las consultas de lectura | AP y AR |
| `netem-*` | Contenedores auxiliares con `tc` | Aplican y retiran los perfiles de red P0–P4 y registran *tr* | AP y AR |
| `prometheus`, `cadvisor`, `grafana` | Prometheus, cAdvisor, Grafana | Recolección y visualización de CPU, RAM y métricas de servicio | AP y AR |
| `orchestrator` | Guion de orquestación (shell o Node.js) | Barajado con semilla, ejecución de celdas, reinicio de estado, verificación y exportación | AP y AR |

**Elección del generador de carga.** Se utiliza **k6** como herramienta única de carga HTTP, por ser scriptable y de bajo consumo. **JMeter se descarta** en este diseño para no duplicar herramientas ni introducir diferencias entre generadores; la elección debe registrarse. k6 cubre el tráfico HTTP del escenario S1, mientras que la sincronización (S2–S4) la ejecuta `client-sim`, porque requiere replicación con base local, algo que un generador HTTP no reproduce.

**Flujo de datos de AP (diseño propuesto).** El cliente registra solicitudes de reserva como documentos **inmutables** con identificador único en su base local, que se replican a CouchDB. `api-rust` procesa esas solicitudes (por ejemplo, mediante el flujo de cambios de CouchDB) y decide la confirmación o el rechazo con control optimista de revisiones, reintentando ante conflictos `409`. De este modo, el árbitro de cupos es único y la replicación no genera conflictos de actualización sobre el mismo documento. Este diseño debe validarse en el piloto; la Fase 1 (sección 5.2) advierte que la seguridad de Rust por sí sola no evita las reservas duplicadas.

**Flujo de datos de AR.** El cliente envía la reserva con `X-Idempotency-Key`; `api-baseline` la procesa en una transacción sobre PostgreSQL con restricciones de unicidad y bloqueo del recurso, según los mecanismos descritos en la Fase 1 (sección 1.2.2.2).

**Monitorización.** CouchDB expone métricas para Prometheus en su documentación oficial; PostgreSQL requeriría un exportador equivalente. Para que la comparación no dependa de instrumentación asimétrica, **las métricas de CPU y RAM de ambos sistemas se toman con la misma herramienta externa (cAdvisor)**, y las métricas internas de cada motor se usan solo como complemento.

### 3.3.2. Diagrama de arquitectura

```mermaid
flowchart LR
    subgraph ORQ["Control del experimento"]
        ORC["orchestrator<br/>semillas, orden, reinicio"]
        NET["netem sidecars<br/>tc netem + tbf"]
    end

    subgraph CLI["Red cliente-servidor degradable"]
        SIM["client-sim<br/>TypeScript/Node.js<br/>PouchDB o cola local"]
        K6["k6<br/>carga HTTP S1"]
    end

    subgraph AP["Arquitectura propuesta AP"]
        RUST["api-rust<br/>Rust + Axum"]
        COUCH[("couchdb<br/>Apache CouchDB")]
    end

    subgraph AR["Arquitectura de referencia AR"]
        NODE["api-baseline<br/>Node.js/TypeScript"]
        PG[("postgres<br/>PostgreSQL")]
    end

    subgraph OBS["Observabilidad"]
        CAD["cAdvisor"]
        PROM["Prometheus"]
        GRAF["Grafana"]
        RES[("Resultados<br/>CSV/JSON + manifiesto")]
    end

    ORC --> SIM
    ORC --> K6
    ORC --> NET
    NET -. "perfiles P0-P4" .-> SIM

    SIM -- "HTTP/REST" --> RUST
    SIM -- "replicación Couch" --> COUCH
    K6 -- "HTTP/REST" --> RUST
    RUST -- "HTTP/JSON" --> COUCH

    SIM -- "HTTP/REST + Idempotency-Key" --> NODE
    K6 -- "HTTP/REST" --> NODE
    NODE -- "SQL" --> PG

    CAD --> PROM --> GRAF
    SIM --> RES
    K6 --> RES
    PROM --> RES
```

> Solo una de las dos arquitecturas (AP o AR) está activa en cada ejecución, mediante los perfiles de Compose. Los componentes de observabilidad miden ambas con el mismo procedimiento.

### 3.3.3. Redes y perfiles de Docker Compose

| Red | Conecta | Degradación |
|---|---|---|
| `edge_net` | `client-sim`, `k6`, APIs y, en AP, CouchDB (puerto de replicación) | **Sí** (perfiles P0–P4) |
| `data_net` | API ↔ base de datos | No |
| `obs_net` | Prometheus, cAdvisor, Grafana | No |

Se usan **perfiles de Compose** (`proposed`, `baseline`, `load`, `observability`, `netem`) para levantar solo los servicios necesarios por ejecución.

### 3.3.4. Esquema ilustrativo de `docker-compose.yml`

> Es un esquema de diseño, no un archivo ejecutado ni completo. Los valores de recursos son provisionales y las imágenes deben fijarse por *digest*.

```yaml
name: ecoturismo-experimento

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
    networks: [data_net, edge_net]
    volumes: [couchdb_data:/opt/couchdb/data]
    healthcheck:
      test: ["CMD", "curl", "-fs", "http://localhost:5984/_up"]
      interval: 5s
      retries: 20

  api-rust:
    profiles: [proposed]
    build: { context: ./rust-api }      # compilación multietapa con --release
    env_file: .env
    <<: *limits
    cpuset: "0-1"
    depends_on: { couchdb: { condition: service_healthy } }
    networks: [data_net, edge_net]

  postgres:
    profiles: [baseline]
    image: postgres@sha256:<DIGEST>
    env_file: .env
    <<: *limits
    cpuset: "2-3"
    networks: [data_net]
    volumes: [pg_data:/var/lib/postgresql/data]

  api-baseline:
    profiles: [baseline]
    build: { context: ./node-api }      # NODE_ENV=production
    env_file: .env
    <<: *limits
    cpuset: "0-1"
    depends_on: [postgres]
    networks: [data_net, edge_net]

  client-sim:
    profiles: [proposed, baseline]
    build: { context: ./client-sim }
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

  netem-client:
    profiles: [netem]
    build: { context: ./netem }         # imagen con iproute2
    cap_add: [NET_ADMIN]
    network_mode: "service:client-sim"  # comparte el espacio de red del cliente

  cadvisor:
    profiles: [observability]
    image: gcr.io/cadvisor/cadvisor@sha256:<DIGEST>
    cpuset: "7"
    networks: [obs_net]

  prometheus:
    profiles: [observability]
    image: prom/prometheus@sha256:<DIGEST>
    networks: [obs_net]

  grafana:
    profiles: [observability]
    image: grafana/grafana@sha256:<DIGEST>
    networks: [obs_net]

networks:
  edge_net: {}
  data_net: { internal: true }
  obs_net: {}

volumes: { couchdb_data: {}, pg_data: {}, results: {} }
```

El sidecar equivalente del lado del servidor (`netem-server`, con `network_mode` apuntando a la API o a CouchDB) completa la simetría descrita en 3.2.5. La interfaz sobre la que actúa `tc` se identifica con un guion que resuelve el dispositivo conectado a `edge_net`, de modo que el tráfico `data_net` no se degrade. Los núcleos asignados (`cpuset`) deben ajustarse al hardware real.

### 3.3.5. Paquete de reproducibilidad

Para que otra persona pueda repetir el experimento, el repositorio contendrá:

| Elemento | Contenido |
|---|---|
| `docker-compose.yml`, `.env.example` | Entorno completo y plantilla de variables sin valores reales |
| `Dockerfile` de cada servicio | Con versiones fijadas |
| `scripts/` | Generador sintético con semilla, orquestador, perfiles de `tc`, scripts de k6, conciliación y exportación |
| `analysis/` | Plan de análisis y código estadístico |
| `manifest.json` por ejecución | Semillas, orden de celdas, perfil de red verificado, *digests* de imágenes, hardware, kernel, versiones y marcas de tiempo |
| `results/` | Datos crudos y procesados, incluidas las ejecuciones descartadas y su motivo |
| `README.md` | Instrucciones paso a paso (por ejemplo, un comando para el piloto y otro para el experimento completo) |

---

## 3.4. Consideraciones éticas y de seguridad

Esta fase amplía la sección 3.4 de la Fase 1 con medidas operativas. El experimento **no involucra personas ni datos reales de terceros**.

### 3.4.1. Datos sintéticos o anonimizados

- **Únicamente datos sintéticos** generados con semilla: negocios, alojamientos, experiencias, turistas y reservas ficticios.
- Los correos usan dominios reservados para pruebas (por ejemplo, `example.test`) y los nombres no corresponden a personas reales; no se usa información personal real de turistas ni propietarios.
- Si se quisiera usar algún dato real del contexto salvadoreño (descripciones de rutas, precios de referencia), se incluirá solo información pública y no personal.
- No se manejan datos de tarjetas: el pago se delega a la pasarela, como establece la Fase 1, y en el laboratorio se simula con un resultado ficticio.

### 3.4.2. Protección de credenciales

- Las credenciales y secretos se gestionan con variables de entorno o mecanismos de secretos de Docker. **No se incluyen en el código ni en el repositorio**; este contiene solo `.env.example`.
- Los archivos `.env` se excluyen del control de versiones (`.gitignore`).
- Se emplean credenciales **distintas por servicio** y de uso exclusivo del laboratorio, que se rotan al terminar el experimento.
- Los registros y los resultados exportados se revisan para comprobar que no contienen secretos antes de compartirlos.
- Los puertos de las bases de datos no se publican en el anfitrión salvo necesidad de diagnóstico.

### 3.4.3. Control de acceso (RBAC) en CouchDB

CouchDB permite controlar el acceso mediante usuarios, roles y el documento de seguridad `_security` de cada base de datos (Apache CouchDB, s. f.-a, s. f.-b).

| Medida | Descripción |
|---|---|
| Acceso autenticado | Habilitar `require_valid_user` para impedir lecturas anónimas |
| Cuenta administradora separada | La cuenta de administración no es la que usa la API ni los clientes |
| Roles | Definir roles de aplicación (por ejemplo, `propietario`, `guia`, `turista`, `api_servicio`) |
| Seguridad por base de datos | Configurar `admins` y `members` en `_security` con los nombres de usuario y roles autorizados |
| Cuenta de servicio de la API | Credenciales con los permisos mínimos que necesita `api-rust` |
| Validación de escrituras | Funciones `validate_doc_update` que comprueben el rol y la forma de los documentos |

**Limitación declarada.** El control de acceso nativo de CouchDB opera principalmente **a nivel de base de datos**, no de documento individual. El aislamiento entre negocios o usuarios exige un diseño de bases separadas (por negocio o por usuario) o una capa de acceso a cargo de la API. Esta decisión de diseño debe documentarse y probarse en el piloto. Se debe verificar además que **la medición del rendimiento se haga con las mismas reglas de acceso activadas**, ya que la autenticación y las validaciones afectan al rendimiento, y las condiciones de seguridad no deben diferir entre AP y AR.

**Decisión sobre cifrado en tránsito.** En el laboratorio, la comunicación se realiza dentro de redes Docker aisladas y **sin TLS en ambas arquitecturas**, para no introducir asimetrías en la medición. Esta decisión se documenta como limitación: en producción el tráfico debe ir cifrado, y su costo no está cubierto por este diseño.

### 3.4.4. Protección de los datos almacenados localmente

- **Minimización:** el cliente conserva únicamente los campos necesarios para la operación sin conexión.
- **Cifrado de campos sensibles** en el cliente con la Web Crypto API, con clave derivada de un secreto del usuario y no almacenada junto a los datos. IndexedDB no cifra el contenido por sí mismo.
- **Mismo módulo de cifrado en AP y AR**, de modo que su costo no favorezca a ninguna arquitectura.
- **Eliminación:** purga de los datos locales al cerrar sesión o expirar la sesión, y borrado de los volúmenes del laboratorio al finalizar cada ejecución.
- En el laboratorio, al usar datos sintéticos, el cifrado se evalúa como mecanismo de diseño, no como protección de información real.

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
6. **Se enuncian las limitaciones**: un solo equipo, datos sintéticos, red emulada, cliente simulado y comparación a nivel de arquitectura completa.
7. **Los cambios respecto de este diseño** (parámetros ajustados tras el piloto, variantes añadidas o suprimidas) se documentan con fecha y justificación.

---

## Síntesis metodológica

| Elemento | Decisión |
|---|---|
| Tipo de estudio | Experimento controlado comparativo, por bloques aleatorizados y pareado |
| Arquitecturas | AP (Rust + CouchDB + TypeScript/Node.js) frente a AR (Node.js/TypeScript + PostgreSQL con cola local idempotente); AR-Rust opcional |
| Métricas principales | Throughput, latencia de sincronización, tasa de errores de sincronización y consumo de recursos |
| Escenarios | S1 carga estable · S2 red degradada · S3 interrupción y recuperación · S4 integridad con cupo limitado |
| Control de red | Linux `tc` (netem y tbf), simétrico, perfiles P0–P4 |
| Entorno | Docker Compose con perfiles, límites idénticos, imágenes por *digest*, k6 y monitorización con cAdvisor/Prometheus/Grafana |
| Análisis | Pruebas pareadas, tamaños de efecto con IC del 95 %, corrección de Holm y regla de unión-intersección para H-T y H-E |
| Pendiente antes del experimento definitivo | Piloto (5 bloques), ajuste de parámetros, análisis de potencia, validación del flujo de reservas de AP y confirmación de AR |

---

## Referencias

Apache CouchDB. (s. f.-a). *Security*. Apache Software Foundation. https://docs.couchdb.org/en/stable/intro/security.html

Apache CouchDB. (s. f.-b). */db/_security*. Apache Software Foundation. https://docs.couchdb.org/en/stable/api/database/security.html

Berger, R. L., y Hsu, J. C. (1996). Bioequivalence trials, intersection-union tests and equivalence confidence sets. *Statistical Science, 11*(4), 283–319. https://doi.org/10.1214/ss/1032280304

Cliff, N. (1993). Dominance statistics: Ordinal analyses to answer ordinal questions. *Psychological Bulletin, 114*(3), 494–509. https://doi.org/10.1037/0033-2909.114.3.494

Efron, B., y Tibshirani, R. J. (1993). *An introduction to the bootstrap*. Chapman & Hall.

Georges, A., Buytaert, D., y Eeckhout, L. (2007). Statistically rigorous Java performance evaluation. En *Proceedings of the 22nd Annual ACM SIGPLAN Conference on Object-Oriented Programming, Systems, Languages, and Applications (OOPSLA '07)* (pp. 57–76). ACM. https://doi.org/10.1145/1297027.1297033

Holm, S. (1979). A simple sequentially rejective multiple test procedure. *Scandinavian Journal of Statistics, 6*(2), 65–70.

Kalibera, T., y Jones, R. (2013). Rigorous benchmarking in reasonable time. En *Proceedings of the 2013 International Symposium on Memory Management (ISMM '13)* (pp. 63–74). ACM. https://doi.org/10.1145/2491894.2464160

Mytkowicz, T., Diwan, A., Hauswirth, M., y Sweeney, P. F. (2009). Producing wrong data without doing anything obviously wrong! En *Proceedings of the 14th International Conference on Architectural Support for Programming Languages and Operating Systems (ASPLOS XIV)* (pp. 265–276). ACM. https://doi.org/10.1145/1508244.1508275

The Linux man-pages project. (s. f.). *tc-netem(8) — Network emulator*. https://man7.org/linux/man-pages/man8/tc-netem.8.html

Wohlin, C., Runeson, P., Höst, M., Ohlsson, M. C., Regnell, B., y Wesslén, A. (2012). *Experimentation in software engineering*. Springer. https://doi.org/10.1007/978-3-642-29044-2

> **Nota de verificación.** Antes de la entrega, confirmar en cada fuente los datos bibliográficos (DOI, volumen y páginas) y revisar la documentación vigente de CouchDB, k6, Docker Compose y cAdvisor, cuyos parámetros y opciones pueden cambiar entre versiones.
