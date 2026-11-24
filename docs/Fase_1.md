**UNIVERSIDAD DE EL SALVADOR**

**FACULTAD MULTIDISCIPLINARIA DE OCCIDENTE**

**DEPARTAMENTO DE INGENIERÍA Y ARQUITECTURA**

<img src="/mnt/data/documentos_markdown/media_PROYECTO_DE_BASES_DE_DATOS_II/media/image1.png" style="width:1.64034in;height:2.02156in" alt="Universidad de El Salvador - Wikipedia, la enciclopedia libre" />

**PROYECTO DE BASES DE DATOS II**

**ASIGNATURA:**

BASES DE DATOS II

**CARRERA:**

INGENIERÍA DE SISTEMAS INFORMÁTICOS

**PRESENTADO POR**

HERRERA DÍAZ, JAVIER ANTONIO HD25004.

ROSALES MORAN, JOSE LUIS RM22065.

GUILLEN HENRIQUEZ, CRISTIAN OSWALDO GH24026.

RIVAS MONROY, EDEN VLADIMIR RM24016.

VASQUEZ CORVERA, WALTER IVAN VC25012.

**DOCENTE**

ING. WILLIAM VIRGILIO ZAMORA GIRON

**20 DE OCTUBRE DE 2026**

SANTA ANA, EL SALVADOR, CENTROAMÉRICA

Fase 1: Definición y Delimitación Técnica del Proyecto: Plataforma de reservas y experiencias para micronegocios de ecoturismo local

# 1. Planteamiento del Problema Contextualizado:

La incorporación estratégica de los micronegocios de ecoturismo rural en la economía digital salvadoreña representa un vector fundamental para el desarrollo socioeconómico incluyente y la dinamización de comunidades históricamente marginadas del crecimiento tecnológico. En El Salvador, las micro, pequeñas y medianas empresas (MIPYMEs) dedicadas al ecoturismo —tales como pequeños hospedajes rurales, guías comunitarios y operadores de recorridos naturales— administran recursos operativos altamente finitos bajo condiciones de elevada vulnerabilidad comercial. La formalización e institucionalización de su gestión tecnológica mediante arquitecturas de software modernas es un imperativo de competitividad; permite desplazar esquemas informales y fragmentados hacia motores unificados de reserva y canales de comercialización directa. Fortalecer esta infraestructura digital no solo amplía la eficiencia operativa de los emprendimientos turísticos, sino que también establece las bases informáticas para mitigar los riesgos derivados de la brecha digital territorial, asegurando la continuidad del negocio, la resiliencia operativa y la integridad de las transacciones comerciales en entornos de conectividad compleja y de alta latencia.

## 1.1. Delimitación Marco-Metodológica del Proyecto

Para estructurar la ejecución del proyecto de manera rigurosa y alineada con los parámetros técnicos del sector informático y las realidades del mercado salvadoreño, se definen los siguientes cuatro pilares metodológicos:

- **Problema Operativo:** Gran parte de los micronegocios de ecoturismo en zonas rurales de El Salvador carecen de un motor unificado de reservas, dependiendo de llamadas telefónicas dispersas, cuadernos de notas en papel y chats de mensajería instantánea. Esta fragmentación genera ineficiencias severas en la actualización de cupos, incertidumbre sobre la disponibilidad real de alojamientos y actividades, vulnerabilidad ante la duplicación de registros y la incapacidad estructural para captar demanda digital de forma automatizada.

- **Hipótesis de Trabajo:** La implementación de una plataforma agregadora de ecoturismo basada en una arquitectura web adaptativa, dotada de un motor de reservas instantáneas y una de pagos integrados, incrementará la ocupación para los pequeños alojamientos y operadores participantes, en comparación con su operación tradicional.

- **Método Científico de Validación:** Se establece un diseño experimental comparativo mediante la evaluación del volumen de reservas mensuales completadas durante un período de prueba de 3 meses. Se comparará el desempeño operativo y financiero de los negocios que utilicen el portal digital frente a un grupo de control equivalente que mantenga su operación tradicional basada en captación por redes sociales y mensajería.

- **Viabilidad Técnica Primaria:** El desarrollo del Producto Mínimo Viable (MVP) se concentra en tres componentes fundamentales: una plataforma web qadaptable optimizada para dispositivos móviles y entornos de baja velocidad, la integración de una pasarela de pagos local adaptada al ecosistema financiera salvadoreña, y un panel de administración simplificado diseñado específicamente para los propietarios y administradores de los micronegocios.

## 1.2 Planteamiento del Problema Contextualizado

La implementación de arquitecturas de software altamente disponibles exige un diagnóstico riguroso de las variables macroeconómicas, geográficas y de infraestructura de telecomunicaciones del entorno donde operará el sistema. En países en desarrollo como El Salvador, omitir las restricciones de red del mundo real conduce inevitablemente al diseño de sistemas frágiles que colapsan ante condiciones operativas adversas. Por tanto, contextualizar el software en la realidad del ecosistema socioeconómico y tecnológico territorial resulta crítico para garantizar la tolerancia a fallos, la integridad transaccional de los datos y la adopción efectiva por parte de las MIPYMEs rurales.

## 1.2.1. Diagnóstico Socioeconómico y Brecha Digital Territorial

**Análisis de la Brecha Digital Rural/Urbana**

El Diagnóstico de Economía Digital de El Salvador publicado por el Banco Mundial (2022) y los estudios de indicadores sociales de la Fundación Salvadoreña para el Desarrollo Económico y Social (FUSADES, 2024) documentan una severa disparidad geográfica en la infraestructura de telecomunicaciones. Mientras que los centros urbanos concentran la mayor densidad de redes móviles de cuarta generación (4G/LTE) y acceso a fibra óptica residencial (Fiber-to-the-Home, FTTH), las zonas rurales exhiben brechas estructurales de conectividad. Según datos oficiales de la Superintendencia General de Electricidad y Telecomunicaciones (SIGET, 2024), aunque la cobertura teórica de telefonía e internet móvil alcanza al 95% de la población a través de redes 3G/4G y existen más de 10.2 millones de líneas móviles activas en el país, únicamente el 35% de los hogares cuenta con acceso a banda ancha fija. Esta limitación afecta directamente a los principales polos de desarrollo ecoturístico del país, localizados en áreas rurales o protegidas como la Ruta de las Flores (Apaneca, Juayúa, Ataco), los alrededores del Parque Nacional El Boquerón y la franja costera de La Libertad. Los informes del Programa de Conectividad Digital Social impulsado por el Banco Interamericano de Desarrollo (BID, 2023) —con un monto aprobado de US\$ 10,165,000— y las evaluaciones de preparación digital del Programa de las Naciones Unidas para el Desarrollo (PNUD, 2024) reafirman que la escasez de redes dorsales (middle-mile) y de acceso de última milla en estos municipios limita la capacidad transaccional de los negocios. Así, la presencia de cobertura móvil nominal no se traduce automáticamente en conectividad funcional para el comercio electrónico.

**Caracterización de la Inestabilidad de Red**

En los territorios ecoturísticos, los microempresarios y guías comunitarios operan casi de forma exclusiva mediante teléfonos inteligentes conectados a redes celulares bajo la modalidad prepago. El perfil técnico de estas conexiones se caracteriza por un patrón de inestabilidad:

1.  **Microcortes de radiofrecuencia:** Interrupciones intermitentes del enlace inalámbrico provocadas por la topografía y la densidad de la cobertura.

2.  **Pérdida de paquetes de datos:** Degradación brusca de la tasa de transferencia que interrumpe sesiones de comunicación TCP/IP activas.

3.  **Picos de latencia superiores a 500 ms:** Tiempos de ida y vuelta de señal (Round-Trip Time, RTT) desproporcionados que superan los umbrales de tolerancia (timeouts) de los clientes HTTP/HTTPS convencionales.

Como evidencian los registros de SIGET, la cobertura móvil por sí sola no garantiza la estabilidad operativa requerida para ejecutar transacciones digitales síncronas. En consecuencia, la red de telecomunicaciones rural en El Salvador debe ser tratada computacionalmente como un medio no confiable y altamente discontinuo.

**Vectores de Impacto en la Operación Ecoturística Diaria**

Esta inestabilidad de la red inalámbrica genera tres focos de fricción operativa directa en la gestión cotidiana de los emprendimientos de ecoturismo:

- **Confirmación e inventario en tiempo real:** Cuando los encargados o guías turísticos se encuentran en campo (caminatas, miradores, zonas de acampar), la imposibilidad de conectarse a un servidor centralizado les impide validar la disponibilidad de cupos en tiempo real. Esto deriva en la pérdida de ventas por falta de respuesta inmediata o en la confirmación indebida de reservas que superan la capacidad física instalada.

- **Procedimientos manuales de contingencia:** Ante la caída de la señal, los propietarios recurren a libretas físicas de papel o conversaciones informales en aplicaciones de mensajería. Aunque este mecanismo sostiene una operación básica, introduce inconsistencias de datos al restablecerse la conexión, requiriendo conciliaciones manuales propensas al error humano.

- **Procesamiento de pagos y transacciones:** Las fluctuaciones de red durante la transmisión de credenciales o tokens hacia las pasarelas bancarias y liquidadores de pago locales provocan interrupciones en la fase de verificación (checkout). Las peticiones quedan incompletas, dejando las transacciones en un estado ambiguo (pending). De acuerdo con la Encuesta Nacional de Acceso a Servicios Financieros del Banco Central de Reserva (BCR, 2022), la incertidumbre en los cobros electrónicos desincentiva la adopción de medios de pago digitales, reduciendo la confianza comercial de las MIPYMEs rurales y de los turistas.

## 1.2.2. Identificación y Desglose Analítico de Cuellos de Botella Tecnológicos

Para construir una arquitectura de software tolerante a fallos y adaptada a la realidad salvadoreña, es indispensable deconstruir analíticamente los cuellos de botella informáticos que se manifiestan en la interfaz de usuario, la base de datos relacional y el servidor de aplicaciones.

### **1.2.2.1. Pérdida de Transacciones Locales y Resiliencia Offline**

**Análisis del Fallo Síncrono:** Las aplicaciones web tradicionales asumen la existencia de un canal de comunicación bidireccional e ininterrumpido entre cliente y servidor. Cuando un usuario (turista o administrador) completa un formulario de reserva e intenta enviar los datos, la interfaz ejecuta una llamada HTTP asíncrona mediante las APIs fetch o XMLHttpRequest (XHR). Si la red sufre un microcorte en ese momento, la petición expira por sobrepasar el tiempo de espera máximo (timeout) o desencadena excepciones de red no capturadas (ERR INTERNET DISCONNECTED). Al carecer de un mecanismo de persistencia intermedia en el dispositivo, la información no enviada se destruye de la memoria volátil del navegador, frustrando la transacción.

**Diferenciación de Escenarios de Error:** Para diseñar una estrategia de recuperación efectiva, es necesario diferenciar formalmente dos escenarios de fallo derivados de la interrupción de red:

- **Operación no enviada:** La petición no logró salir del dispositivo debido a la falta total de enlace. Los datos existen únicamente en la memoria temporal del navegador. El riesgo principal es la pérdida definitiva de la información si el usuario recarga la página o cierra el navegador.

- **Operación enviada sin confirmación:** La petición superó el enlace ascendente, llegó al servidor y la reserva fue procesada e insertada en la base de datos central. Sin embargo, el microcorte ocurrió en el canal descendente, impidiendo que el mensaje de confirmación HTTP 200 OK retornara al cliente. La interfaz asume que la operación falló. Si el usuario reintenta la acción, enviará un nuevo registro idéntico, generando reservas duplicadas en el servidor.

**Estrategia Offline-First y Almacenamiento Local:** La resiliencia transaccional exige adoptar un patrón arquitectónico Offline-First (Primero Offline). Bajo este modelo, las acciones de escritura generadas en la interfaz no intentan impactar inmediatamente la red pública; en su lugar, se persisten en un almacenamiento local estructurado dentro del dispositivo cliente. Para Aplicaciones Web Progresivas (PWA), la tecnología estándar recomendada es IndexedDB, una base de datos NoSQL transaccional, orientada a objetos y clave-valor embebida en el navegador.

**Sincronización Diferida con Background Synchronization API:** Una vez asegurada la transacción en IndexedDB, la PWA delega la transmisión diferida al Service Worker utilizando la API de Sincronización en Segundo Plano (Background Synchronization API; Mozilla Developer Network \[MDN\], 2024). La interfaz SyncManager permite registrar un evento de sincronización etiquetado. El Service Worker escucha dicho evento a través de la interfaz SyncEvent y procesa de forma autónoma la cola de envíos tan pronto como el dispositivo recupera un enlace estable.

**Evaluación de Compatibilidad y Mitigación:** Según las tablas oficiales de MDN Web Docs (2024), la Background Synchronization API posee soporte en Chrome, Edge, Opera y Samsung Internet, pero carece de soporte en Safari (iOS/macOS) y Firefox. Para mitigar esta limitación, la arquitectura adopta una estrategia de tres capas: (a) persistencia local garantizada en IndexedDB, (b) reintentos con decaimiento exponencial (Exponential Backoff with Jitter) escuchando el evento online de la ventana, y (c) procesamiento de idempotencia mediante cabeceras X-Idempotency-Key (UUIDv4) en el servidor backend.

### **1.2.2.2. Bloqueos y Concurrencia en Bases de Datos Relacionales**

**Análisis de Condición de Carrera (Race Conditions):** Un problema crítico en sistemas de reservas es la sobreventa (overbooking) producida por accesos concurrentes a recursos finitos sin aislamiento transaccional adecuado.

**Mecanismos de Bloqueo en PostgreSQL:** PostgreSQL implementa Multiversion Concurrency Control (MVCC; PostgreSQL, 2021). De acuerdo con la documentación oficial de PostgreSQL 18 (2024), el uso de SELECT ... FOR NO KEY UPDATE permite bloquear filas contra modificaciones concurrentes sin bloquear consultas que solo verifican claves foráneas, reduciendo la contención de bloqueos (lock contention). Ante niveles de aislamiento SERIALIZABLE, PostgreSQL detecta anomalías y emite el código de error 40001 (serialization failure), requiriendo reintentos automáticos en la capa de aplicación.

**Limitaciones en Motores Embebidos (SQLite):** SQLite en modo Write-Ahead Logging (WAL) permite múltiples lectores pero impone la restricción estricta de un solo escritor activo a nivel de archivo (SQLite, 2024). Las escrituras concurrentes generan errores SQLITE BUSY o SQLITE BUSY SNAPSHOT, por lo que SQLite se restringe únicamente al almacenamiento local en el cliente y no a la base de datos centralizada.

### **1.2.2.3. Sobrecarga del Servidor por Procesamiento Síncrono Bloqueante**

**Agotamiento de Recursos (Thread Starvation):** Los servidores síncronos tradicionales asignan un hilo por petición. Durante operaciones de Entrada/Salida (E/S) lentas —como llamadas a pasarelas de pago o APIs bancarias locales (ACH, SPM/BCR)—, los hilos permanecen retenidos en estado *I/O Wait*. Durante picos de tráfico, esto provoca agotamiento de hilos (Thread Starvation) y caídas de servicio (HTTP 504 Timeout).

**Modelo Orientado a Eventos (NGINX / Node.js):** La arquitectura se basa en un modelo asíncrono no bloqueante guiado por bucles de eventos (Event Loop; NGINX, 2023), utilizando llamadas multiplexadas de sistema (epoll en Linux, kqueue en BSD) para atender miles de conexiones con un consumo de recursos constante y reducido.

## 1.2.3. Síntesis Técnica, Sustento Documental y Precisiones Metodológicas

**Pregunta Central de Investigación:** ¿Cómo diseñar e implementar una plataforma de reservas y experiencias para micronegocios de ecoturismo local en El Salvador que permita mantener la continuidad de las operaciones ante conexiones inestables, garantizar la integridad de las reservas concurrentes y ofrecer tiempos de respuesta adecuados durante períodos de elevada demanda?

**Nota Metodológica Obligatoria:** Se declara explícitamente que los escenarios de duplicación de reservas, caídas de red, picos de latencia superiores a 500 ms, tasas de sobreventa y agotamiento de hilos en los servidores detallados en este documento representan modelos de simulación técnica y análisis teóricos fundamentados en informes especializados en ciencias de la computación y arquitectura de software. No constituyen métricas empíricamente medidas sobre el terreno en negocios turísticos salvadoreños específicos. Su inclusión cumple la función metodológica de justificar las decisiones de diseño arquitectónico para garantizar la tolerancia a fallos del sistema.

# 2. Formulación de la pregunta de investigación

El desarrollo de una plataforma de reservas y experiencias para micronegocios de ecoturismo local requiere una arquitectura de software que permita procesar transacciones de manera eficiente, mantener la integridad de la información y garantizar la sincronización de datos en entornos donde la conectividad a Internet puede ser limitada o intermitente.

Esta necesidad resulta especialmente relevante para los emprendimientos turísticos ubicados en zonas rurales de El Salvador, donde las interrupciones de conexión pueden afectar la actualización de disponibilidad, el registro de reservaciones y la consulta de información.

Para abordar esta problemática, se propone una arquitectura que integre Rust como tecnología exclusiva del backend, Apache CouchDB como sistema de persistencia documental y sincronización distribuida, y TypeScript/Node.js para el desarrollo del cliente web.

Pregunta técnica de investigación:

¿En qué medida la implementación de una arquitectura de software con backend exclusivo en Rust, persistencia local y sincronización distribuida mediante Apache CouchDB, y un cliente web desarrollado con TypeScript/Node.js, permite incrementar el rendimiento de procesamiento de transacciones (throughput) y reducir la tasa de errores de sincronización, en comparación con una arquitectura de backend monolítico tradicional, bajo condiciones simuladas de conectividad intermitente y recursos de red limitados?

Esta pregunta busca evaluar cuantitativamente el comportamiento de la arquitectura propuesta frente a una solución tradicional, mediante pruebas controladas que permitan identificar diferencias en rendimiento, consumo de recursos y confiabilidad de la sincronización.

## 2.1. Identificación de la tríada técnica

La tríada técnica está constituida por tres elementos fundamentales: variable independiente, variable dependiente y contexto o entorno controlado.

### **A. Variable independiente (VI)**

Arquitectura de software distribuida basada en Rust, Apache CouchDB y TypeScript/Node.js.

La variable independiente corresponde al tipo de arquitectura tecnológica implementada para gestionar las operaciones de la plataforma de reservas.

La arquitectura propuesta estará conformada por los siguientes componentes:

- Backend en Rust: encargado de implementar la API REST, gestionar la lógica de negocio, procesar solicitudes y controlar las operaciones relacionadas con las reservaciones.

- Base de datos Apache CouchDB: responsable del almacenamiento de documentos JSON, la persistencia de información y la replicación de datos entre instancias mediante el protocolo Couch Replication Protocol.

- Cliente web en TypeScript/Node.js: encargado de proporcionar una interfaz responsive para que los turistas consulten servicios y realicen reservas, mientras los propietarios administran sus alojamientos y experiencias.

- Mecanismo de sincronización distribuida: encargado de intercambiar actualizaciones entre las instancias de CouchDB después de interrupciones de conectividad, con mecanismos definidos para detectar y gestionar conflictos.

Para efectos de la investigación, esta arquitectura será comparada con una implementación de referencia basada en un backend monolítico tradicional.

### **B. Variable dependiente (VD)**

Rendimiento y confiabilidad de las operaciones de procesamiento y sincronización de datos.

La variable dependiente corresponde a los resultados cuantitativos obtenidos durante las pruebas de funcionamiento de ambas arquitecturas.

Se evaluará mediante los siguientes indicadores:

| **Indicador**                     | **Descripción**                                                                                 | **Unidad de medida**    |
|-----------------------------------|-------------------------------------------------------------------------------------------------|-------------------------|
| Throughput transaccional          | Cantidad de operaciones completadas correctamente por unidad de tiempo.                         | Transacciones/segundo   |
| Throughput de sincronización      | Cantidad de documentos sincronizados correctamente por unidad de tiempo.                        | Documentos/segundo      |
| Latencia de sincronización        | Tiempo transcurrido desde el restablecimiento de la conexión hasta completar la sincronización. | Milisegundos o segundos |
| Tasa de errores de sincronización | Proporción de operaciones de sincronización que no finalizan correctamente.                     | Porcentaje (%)          |
| Consumo de memoria RAM            | Cantidad de memoria utilizada por los procesos del servidor durante las pruebas.                | MB                      |

Para garantizar que los resultados sean comparables, se utilizarán las mismas cargas de trabajo, volúmenes de datos y condiciones de infraestructura para ambas implementaciones.

### **C. Contexto o entorno controlado**

Pruebas de estrés y simulación de conectividad intermitente mediante contenedores Docker aislados.

La evaluación se realizará en un entorno experimental controlado que permita reproducir condiciones de conectividad similares a las que podrían presentarse en emprendimientos turísticos ubicados en zonas rurales.

Se utilizará Docker para desplegar los componentes del sistema de forma aislada y herramientas de simulación de red para modificar parámetros como latencia, pérdida de paquetes y ancho de banda disponible.

Las condiciones de evaluación incluirán:

- Conectividad estable: funcionamiento de referencia sin interrupciones artificiales.

- Conectividad limitada: reducción del ancho de banda disponible.

- Pérdida de paquetes: simulación de fallos parciales durante la transmisión de información.

- Interrupción temporal: desconexión de los servicios de sincronización y posterior restablecimiento de la comunicación.

- Carga concurrente: ejecución de múltiples operaciones de consulta y reservación para evaluar el comportamiento del sistema bajo demanda.

Los escenarios se ejecutarán utilizando condiciones equivalentes para ambas arquitecturas, con el propósito de obtener resultados reproducibles y reducir la influencia de factores externos.

## 2.2. Operacionalización de las variables

Para transformar la pregunta técnica en un proceso de evaluación cuantitativa, se establecen las siguientes métricas y procedimientos de medición.

| **Variable**                 | **Indicador**        | **Procedimiento de medición**                                                                    |
|------------------------------|----------------------|--------------------------------------------------------------------------------------------------|
| VI: Arquitectura de software | Tipo de arquitectura | Comparación entre arquitectura propuesta y arquitectura monolítica de referencia.                |
| VD: Rendimiento              | Throughput           | Número de transacciones exitosas dividido entre el tiempo total de ejecución.                    |
| VD: Sincronización           | Latencia             | Tiempo necesario para sincronizar los documentos pendientes después de recuperar la conexión.    |
| VD: Confiabilidad            | Tasa de errores      | Porcentaje de operaciones de sincronización fallidas respecto al total de operaciones evaluadas. |
| VD: Uso de recursos          | Memoria RAM          | Registro del consumo de memoria de los servicios durante las pruebas de carga.                   |
| Entorno controlado           | Condiciones de red   | Configuración reproducible de latencia, ancho de banda y pérdida de paquetes en Docker.          |

### **2.2.1. Fórmulas de evaluación**

1\. Throughput transaccional

$T = \frac{N}{t}$

Donde:

- $T$: throughput en transacciones por segundo.

- $N$: número de transacciones completadas exitosamente.

- $t$: tiempo total de ejecución en segundos.

2\. Tasa de errores de sincronización

$TE = \frac{E}{S} \times 100$

Donde:

- $TE$: tasa de errores de sincronización.

- $E$: número de operaciones de sincronización fallidas.

- $S$: total de operaciones de sincronización evaluadas.

3\. Latencia de sincronización

$L_{s} = t_{f} - t_{r}$

Donde:

- $L_{s}$: latencia de sincronización.

- $t_{f}$: instante en que finaliza la sincronización de los datos pendientes.

- $t_{r}$: instante en que se restablece la conectividad.

4\. Mejora porcentual del throughput

$M_{T} = \frac{T_{p} - T_{m}}{T_{m}} \times 100$

Donde:

- $M_{T}$: mejora porcentual del throughput.

- $T_{p}$: throughput de la arquitectura propuesta.

- $T_{m}$: throughput de la arquitectura monolítica tradicional.

Estas métricas permitirán determinar si la arquitectura propuesta presenta mejoras cuantificables respecto a la implementación de referencia.

## 2.3. Relación de la tríada técnica con el proyecto

La formulación de esta pregunta técnica se relaciona directamente con las necesidades operativas de la plataforma de reservas y experiencias para micronegocios de ecoturismo local.

Al tratarse de un sistema que administrará información de alojamientos, disponibilidad y reservaciones, resulta fundamental que las operaciones puedan procesarse eficientemente y que los datos permanezcan consistentes después de interrupciones de conectividad.

La integración de Rust, Apache CouchDB y TypeScript/Node.js busca ofrecer una solución tecnológica que combine rendimiento, flexibilidad de almacenamiento y capacidad de sincronización distribuida.

Mediante las pruebas experimentales se pretende determinar si estas características representan ventajas medibles frente a una arquitectura monolítica tradicional, proporcionando evidencia técnica para justificar la selección tecnológica del proyecto.

# 3. Validación de Viabilidad (Filtro FINER)

Antes de ejecutar las pruebas de rendimiento y resiliencia descritas en los objetivos, es necesario verificar que la pregunta técnica planteada cumpla los criterios de calidad de una investigación aplicada. Para ello se utiliza el filtro FINER (Factible, Interesante, Novedosa, Ética y Relevante), que permite evaluar si el proyecto puede ejecutarse con los recursos disponibles, si aporta valor y si se desarrolla de forma responsable. Esta validación aplica a la pregunta central del proyecto: determinar en qué medida una arquitectura con backend en Rust, sincronización mediante Apache CouchDB y un cliente en Dart/Flutter o TypeScript/Node.js optimiza el throughput y reduce los errores de sincronización frente a un backend monolítico tradicional bajo condiciones de red intermitente.

## 3.1. Factible

El proyecto es factible desde los puntos de vista tecnológico, económico y operativo.

**Factibilidad tecnológica:** Todas las herramientas son de código abierto y cuentan con documentación oficial y comunidades activas: Rust para el backend, Apache CouchDB como base de datos documental con replicación nativa, y Flutter o TypeScript/Node.js para el cliente. Además, la comunicación entre el backend y CouchDB se realiza por HTTP/REST, un protocolo estándar que no requiere controladores propietarios.

**Factibilidad económica:** No hay costos de licenciamiento de software privativo. Las pruebas se ejecutan en contenedores Docker sobre equipos de desarrollo comunes, por lo que no se requiere infraestructura en la nube ni hardware especializado.

**Factibilidad experimental:** La simulación de pérdida de paquetes, latencia elevada y ancho de banda limitado puede realizarse en entornos Docker aislados, lo que permite repetir las pruebas bajo condiciones controladas y comparables entre la arquitectura propuesta y la monolítica de referencia.

**Factibilidad operativa:** El MVP se limita a los componentes definidos en el alcance (reservas, sincronización y panel de administración simplificado), y las metas de la sección 4.3 son iniciales y ajustables según los recursos disponibles.

> Riesgos identificados y mitigación:

| **Riesgo**                                                                   | **Mitigación**                                                                                                               |
|------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------|
| Curva de aprendizaje de Rust para el equipo                                  | Delimitar el alcance del backend a las reglas de negocio esenciales y trabajar con módulos pequeños y probados por separado. |
| Conflictos de replicación en CouchDB al sincronizar                          | Definir desde el diseño una estrategia de resolución de conflictos y registrarlos como parte de las métricas de error.       |
| Soporte limitado de la Background Synchronization API en algunos navegadores | Aplicar la estrategia de tres capas ya descrita (IndexedDB, reintentos con *backoff* exponencial e idempotencia).            |
| Tiempo y recursos de hardware limitados                                      | Priorizar los indicadores principales y documentar cualquier meta no alcanzada con los datos obtenidos.                      |

## 3.2. Interesante

El tema resulta de interés técnico y social. En lo técnico, permite estudiar de forma práctica problemas centrales de las bases de datos distribuidas: replicación, consistencia eventual, concurrencia y tolerancia a fallos. En lo social, responde a una necesidad real de los micronegocios de ecoturismo rural, que operan con conectividad inestable y dependen de llamadas, cuadernos de papel y mensajería instantánea para gestionar sus reservas. Para el equipo, la combinación de un motor documental (CouchDB), un lenguaje de sistemas (Rust) y un cliente con persistencia local ofrece un campo de aprendizaje alineado con los contenidos de Bases de Datos II.

## 3.3. Novedosa

La novedad del proyecto no radica en inventar una tecnología nueva, sino en la forma de evaluarla. Si bien el patrón offline-first y la replicación de CouchDB son conocidos, el aporte consiste en medir, bajo condiciones de red degradada reproducibles, el comportamiento de un backend en Rust que se comunica con CouchDB mediante HTTP/REST, y compararlo con un backend monolítico tradicional en las mismas condiciones. Además, se aplica este análisis a un contexto concreto, el ecoturismo rural salvadoreño, donde la bibliografía técnica es escasa. La novedad se plantea como una contribución comparativa y contextual, y no como una afirmación absoluta de que nadie haya estudiado antes estas tecnologías.

## 3.4. Ética

El proyecto no involucra experimentación con personas ni recolección de datos reales de terceros. Aun así, se consideran los siguientes aspectos éticos:

**Datos de prueba:** Las pruebas se realizan con datos ficticios o sintéticos, evitando el uso de información personal real de turistas o propietarios.

**Seguridad de credenciales:** Las credenciales y llaves de acceso se gestionarán mediante variables de entorno o mecanismos seguros, sin incluirlas en el código fuente ni en repositorios públicos.

**Almacenamiento local:** Los datos sensibles conservados en el dispositivo del cliente deberán protegerse mediante cifrado y limitarse a lo estrictamente necesario para la operación sin conexión.

**Pagos:** El sistema no almacenará datos de tarjetas; el procesamiento de pagos se delegará a la pasarela de pagos local, que es quien maneja esa información.

**Honestidad en los resultados:** Los resultados se reportarán tal como se obtengan, incluyendo las metas no alcanzadas, y se mantendrá la distinción declarada en la nota metodológica entre simulaciones técnicas y mediciones empíricas en el terreno.

**Cumplimiento normativo:** En una eventual puesta en producción, se deberá respetar la normativa salvadoreña aplicable en materia de protección de datos personales y de comercio electrónico.

## 3.5. Relevante

El proyecto es relevante en tres niveles. En el académico, aplica conceptos de bases de datos distribuidas, replicación, control de concurrencia y rendimiento, propios de la asignatura. En el tecnológico, aborda un problema vigente de la ingeniería de software: construir sistemas que sigan funcionando con redes poco confiables, algo común en sistemas distribuidos y de borde (Edge Computing). En el social, sus resultados pueden orientar el diseño de herramientas digitales para MIPYMEs rurales, contribuyendo a reducir la brecha digital territorial y a mejorar la continuidad de sus operaciones. Además, la arquitectura y la metodología de pruebas son replicables en otros sectores con condiciones de conectividad similares.

## 3.6. Síntesis de la validación

| **Criterio**        | **Resultado** | **Justificación breve**                                                                                       |
|---------------------|---------------|---------------------------------------------------------------------------------------------------------------|
| **F** (Factible)    | Cumple        | Tecnologías abiertas, sin costo de licencias, pruebas reproducibles en Docker y alcance acotado.              |
| **I** (Interesante) | Cumple        | Aborda problemas reales de conectividad y aplica conceptos centrales de bases de datos distribuidas.          |
| **N** (Novedosa)    | Cumple        | Evaluación comparativa de Rust y CouchDB en esquema *offline-first* bajo red degradada, en un contexto local. |
| **E** (Ética)       | Cumple        | Datos sintéticos, manejo seguro de credenciales, cifrado local y reporte honesto de resultados.               |
| **R** (Relevante)   | Cumple        | Aporte académico, técnico y social para MIPYMEs rurales.                                                      |

# 4. Objetivos Cuantitativos e Independencia Funcional:

## **4.1. Objetivo general**

Evaluar el rendimiento, la eficiencia de procesamiento y la resiliencia de una arquitectura de software distribuida basada en un backend desarrollado en Rust, una base de datos Apache CouchDB y un cliente desarrollado con Dart/Flutter o TypeScript/Node.js, con el propósito de garantizar la continuidad operativa de una plataforma de reservas y experiencias de ecoturismo local ante interrupciones o inestabilidad de la conectividad a internet.

La evaluación se realizará mediante pruebas controladas que permitan comparar el comportamiento de la arquitectura propuesta con el de un backend monolítico tradicional, considerando el tiempo de respuesta, la cantidad de transacciones procesadas, el consumo de memoria y la capacidad de sincronización de los datos al restablecerse la conexión.

## **4.2. Objetivos específicos**

1\. Medir el rendimiento del procesamiento de transacciones: determinar la cantidad de documentos o transacciones que la arquitectura puede procesar por segundo, utilizando pruebas de carga con diferentes volúmenes de solicitudes.

2\. Evaluar la latencia del sistema: medir el tiempo de respuesta de las operaciones principales, como la consulta de alojamientos, el registro de reservas y la actualización de información, tanto en condiciones de conectividad estable como durante situaciones de red intermitente.

3\. Cuantificar el consumo de recursos: registrar el uso de memoria RAM y de CPU del backend desarrollado en Rust durante las pruebas de funcionamiento, identificando si el sistema mantiene un consumo eficiente bajo diferentes niveles de carga.

4\. Determinar la tasa de éxito de la sincronización: calcular el porcentaje de documentos y transacciones que se sincronizan correctamente entre las instancias de Apache CouchDB una vez restablecida la conexión a internet.

5\. Evaluar la continuidad operativa sin conexión: comprobar la capacidad del cliente para registrar y conservar temporalmente las operaciones permitidas cuando no exista conexión, evitando la pérdida de información y facilitando su posterior sincronización.

6\. Comparar la arquitectura propuesta con una solución tradicional: ejecutar pruebas bajo condiciones equivalentes para identificar diferencias en el rendimiento, los tiempos de respuesta, el consumo de recursos y la frecuencia de errores de sincronización.

## **4.3. Metas cuantitativas e indicadores de evaluación**

Para cumplir con los objetivos, se proponen los siguientes indicadores. Las cifras son metas iniciales sugeridas para las pruebas del proyecto; no son resultados obtenidos ni valores establecidos expresamente en el documento original.

| **Indicador**                      | **Meta propuesta**                                                                                                                  | **Forma de medición**                                                           |
|------------------------------------|-------------------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------|
| Rendimiento de procesamiento       | Alcanzar al menos 10 documentos por segundo bajo una carga de prueba definida.                                                      | Cantidad de documentos procesados por segundo.                                  |
| Tiempo de respuesta                | Mantener el percentil 95 de las operaciones principales por debajo de 500 milisegundos en condiciones de red estable.               | Medición de latencia durante las solicitudes.                                   |
| Éxito de sincronización            | Lograr al menos un 95 % de sincronizaciones correctas durante las pruebas controladas.                                              | Porcentaje de documentos sincronizados correctamente.                           |
| Recuperación tras una interrupción | Sincronizar los registros pendientes en un máximo de 10 segundos después de recuperar la conexión, para un lote de prueba definido. | Tiempo transcurrido entre la reconexión y la finalización de la sincronización. |
| Uso de memoria RAM                 | Mantener el consumo del backend por debajo de 512 MB durante la carga de prueba establecida.                                        | Registro del consumo de memoria del proceso.                                    |
| Errores de sincronización          | Mantener una tasa de errores inferior al 5 % durante las pruebas diseñadas para evaluar la replicación.                             | Proporción de operaciones de sincronización fallidas.                           |

Estas metas deberán validarse mediante pruebas repetibles, con condiciones de hardware, volumen de datos y conectividad claramente documentadas. Si los recursos disponibles no permiten alcanzar alguna meta, se deberá registrar el resultado y justificarlo mediante los datos obtenidos.

## **4.4. Independencia funcional de la arquitectura**

La independencia funcional consiste en organizar la plataforma en componentes con responsabilidades claramente definidas, de manera que cada uno pueda desarrollarse, probarse y mantenerse sin depender innecesariamente de la implementación interna de los demás.

Para el presente proyecto, la arquitectura se organizará en los siguientes componentes:

**a) Cliente de la aplicación**

Será responsable de proporcionar la interfaz para que los propietarios de alojamientos, guías turísticos y clientes puedan consultar experiencias, administrar información y gestionar reservas. También deberá permitir conservar las operaciones compatibles con el funcionamiento sin conexión para su posterior sincronización.

**b) Backend desarrollado en Rust**

Se encargará de procesar las solicitudes, aplicar las reglas de negocio, validar los datos y gestionar la comunicación entre el cliente y la base de datos. La lógica de las reservas y las validaciones principales se centralizarán en este componente para mantener un comportamiento consistente.

**c) Base de datos Apache CouchDB**

Será responsable de almacenar la información de la plataforma mediante documentos JSON y facilitar la replicación de datos entre las instancias configuradas. Esto permitirá evaluar la sincronización y recuperación de información ante interrupciones de conectividad.

**d) Mecanismo de sincronización**

Gestionará la actualización de los datos pendientes una vez recuperada la conexión. Deberá permitir identificar los registros que se han sincronizado correctamente y detectar posibles errores o conflictos que requieran tratamiento.

**e) Comunicación entre los componentes**

La interacción entre el cliente y el backend se realizará mediante una interfaz de comunicación definida, utilizando HTTP/REST. De esta forma, los componentes podrán modificarse o mantenerse de manera independiente siempre que se respeten los contratos de comunicación establecidos.

En conjunto, esta separación busca reducir el acoplamiento entre los componentes, facilitar las pruebas individuales y permitir que la plataforma continúe realizando las operaciones compatibles con el modo sin conexión, sin depender permanentemente de un servidor centralizado disponible.

## **4.5. Criterio de comprobación**

La independencia funcional y los objetivos cuantitativos se verificarán mediante pruebas individuales y pruebas de integración. Se simularán escenarios de conectividad estable, pérdida temporal de conexión, recuperación de red y aumento de solicitudes concurrentes.

Los resultados permitirán determinar si la arquitectura cumple las metas cuantitativas propuestas y si la separación de responsabilidades contribuye a mejorar la continuidad operativa de la plataforma. La comparación con una arquitectura monolítica tradicional se realizará utilizando condiciones de prueba equivalentes, de modo que las diferencias observadas puedan atribuirse razonablemente a las características de las soluciones evaluadas.

# 5. Evolución y Justificación del Tema:

## 5.1. Evolución del tema

La transformación digital ha impulsado cambios significativos en la manera en que las empresas turísticas ofrecen sus servicios y gestionan sus operaciones. Tradicionalmente, los pequeños emprendimientos de ecoturismo han dependido de llamadas telefónicas, mensajes por redes sociales y registros manuales para administrar sus reservaciones. Aunque estos mecanismos permiten establecer comunicación directa con los clientes, presentan limitaciones relacionadas con la disponibilidad de información, la organización de reservas y la automatización de procesos.

Como respuesta a estas necesidades, han surgido plataformas digitales que centralizan la publicación de alojamientos, experiencias turísticas y servicios de reservación. Sin embargo, los micronegocios rurales pueden enfrentar barreras económicas y tecnológicas para adoptar soluciones especializadas.

En este contexto, el proyecto Plataforma de Reservas y Experiencias para Micronegocios de Ecoturismo Local propone desarrollar una solución web que facilite la administración de alojamientos y experiencias turísticas, permitiendo consultar disponibilidad, realizar reservaciones y gestionar información desde una interfaz accesible.

La evolución tecnológica del proyecto contempla la utilización de herramientas modernas como Rust, Apache CouchDB y tecnologías de desarrollo del lado del cliente, con el propósito de construir una plataforma segura, eficiente, adaptable y capaz de responder a las necesidades de los emprendimientos turísticos locales.

## 5.2. Justificación de la elección de Rust

Se propone utilizar Rust como lenguaje principal para desarrollar la lógica del servidor y los servicios encargados de gestionar las reservaciones, usuarios y operaciones de la plataforma.

Rust destaca por ofrecer un alto rendimiento y mecanismos de seguridad de memoria sin depender de un recolector de basura. Su modelo de propiedad (ownership) y préstamos (borrowing) permite detectar durante la compilación numerosos errores relacionados con el acceso a memoria y la concurrencia.

Estas características resultan especialmente importantes para una plataforma de reservas, donde varios usuarios podrían consultar o solicitar simultáneamente un mismo alojamiento.

La utilización de Rust se justifica por los siguientes aspectos:

- **Seguridad de concurrencia**: permite desarrollar servicios concurrentes reduciendo el riesgo de condiciones de carrera sobre datos en memoria.

- **Alto rendimiento**: facilita el procesamiento eficiente de solicitudes y operaciones del servidor.

- **Confiabilidad**: su sistema de tipos y sus verificaciones durante la compilación contribuyen a prevenir errores.

- **Escalabilidad**: permite construir servicios capaces de atender un número creciente de solicitudes, siempre que la arquitectura y la infraestructura estén diseñadas adecuadamente.

Por estas razones, Rust constituye una alternativa adecuada para implementar el backend de la plataforma, especialmente en operaciones que requieren confiabilidad, como la validación de disponibilidad y el procesamiento de reservaciones.

Es importante señalar que la seguridad de concurrencia de Rust no evita por sí sola las reservas duplicadas: también será necesario implementar controles de consistencia en la base de datos y en la lógica de negocio.

## 5.3. Justificación de la elección de Apache CouchDB

Para el almacenamiento de la información se propone utilizar Apache CouchDB, una base de datos NoSQL orientada a documentos que utiliza JSON como formato principal de representación de datos.

A diferencia de las bases de datos relacionales tradicionales, CouchDB no exige que todos los documentos compartan una estructura rígida. Esto representa una ventaja para el proyecto, debido a que los micronegocios turísticos pueden ofrecer servicios con características diferentes, como alojamientos, recorridos guiados, actividades recreativas y paquetes turísticos.

Por ejemplo, un documento correspondiente a una cabaña puede contener información sobre habitaciones, capacidad y servicios incluidos, mientras que un documento de una experiencia turística puede almacenar duración, dificultad y número máximo de participantes.

La elección de CouchDB se fundamenta en las siguientes características:

- **Modelo flexible basado en JSON**: permite representar distintos tipos de servicios turísticos sin imponer un esquema uniforme.

- **Facilidad de integración**: su interfaz HTTP y su uso de JSON facilitan la comunicación con servicios desarrollados en Rust.

- **Replicación de datos**: mediante el Couch Replication Protocol, permite sincronizar documentos entre instancias de CouchDB.

- **Disponibilidad de información**: la replicación puede contribuir a mantener copias de datos en diferentes servidores o entornos, según la arquitectura implementada.

- **Adaptabilidad**: permite incorporar nuevas propiedades y tipos de experiencias turísticas conforme evolucionen los requisitos del sistema.

La replicación constituye una característica especialmente relevante para un proyecto orientado a zonas rurales, donde la conectividad puede ser limitada o intermitente. No obstante, su aprovechamiento requiere diseñar mecanismos de sincronización y resolución de conflictos; CouchDB no garantiza automáticamente la operación sin conexión de toda la aplicación.

En consecuencia, Apache CouchDB representa una opción adecuada para almacenar información heterogénea de los negocios turísticos, sus servicios y sus reservaciones.

## 5.4. Justificación de la tecnología del cliente: TypeScript y Node.js

Para el desarrollo de la plataforma web se propone utilizar TypeScript y Node.js, debido a su flexibilidad y compatibilidad con tecnologías modernas de desarrollo web.

TypeScript permite incorporar tipado estático al desarrollo con JavaScript, lo que facilita la detección temprana de errores, la organización del código y el mantenimiento de aplicaciones que crecen progresivamente.

Por su parte, Node.js proporciona un entorno de ejecución que puede utilizarse para herramientas de desarrollo, compilación, servidores web y otras funcionalidades complementarias.

Su utilización en este proyecto se justifica mediante los siguientes aspectos:

- **Desarrollo web responsive**: permite construir interfaces adaptables a computadoras, tabletas y teléfonos móviles mediante frameworks y tecnologías web complementarias.

- **Mantenibilidad**: el sistema de tipos de TypeScript facilita la organización de componentes y estructuras de datos.

- **Integración con Rust**: el cliente puede consumir los servicios REST del backend mediante solicitudes HTTP y respuestas JSON.

- **Flexibilidad de despliegue**: la aplicación web puede distribuirse mediante un servidor o servicio de alojamiento compatible.

- **Ecosistema de herramientas**: existe una amplia variedad de bibliotecas y frameworks para desarrollar interfaces, formularios, calendarios y paneles administrativos.

## 5.5. Integración de las tecnologías propuestas

La combinación de Rust, Apache CouchDB y TypeScript/Node.js permitirá establecer una arquitectura organizada por responsabilidades, separando la presentación de información, el procesamiento de las operaciones y el almacenamiento de los datos.

Esta arquitectura facilitará la separación de responsabilidades y permitirá realizar modificaciones en la interfaz sin afectar directamente la lógica del servidor o la estructura de almacenamiento.

Asimismo, permitirá desarrollar módulos independientes para la administración de usuarios, publicación de experiencias, gestión de reservas y consulta de estadísticas.

## 5.6. Justificación general de la propuesta tecnológica

La selección de estas tecnologías responde a la necesidad de construir una plataforma capaz de atender los desafíos operativos de los micronegocios de ecoturismo local.

Rust aportará rendimiento y seguridad en el procesamiento de solicitudes; Apache CouchDB ofrecerá flexibilidad para almacenar información turística diversa y mecanismos de replicación; mientras que TypeScript y Node.js facilitarán el desarrollo y despliegue de una interfaz web adaptable a distintos dispositivos.

Desde una perspectiva académica, esta combinación también permitirá aplicar conocimientos relacionados con programación de sistemas, concurrencia, bases de datos NoSQL, desarrollo web y arquitectura de software.

Finalmente, la implementación de la plataforma permitirá evaluar la hipótesis de investigación, mediante la comparación de los indicadores de ocupación de fin de semana durante el período de estudio establecido.

De esta manera, el proyecto no solamente busca desarrollar una solución tecnológica funcional, sino también generar evidencia cuantitativa sobre el posible impacto de la digitalización en la gestión de reservas de los pequeños emprendimientos turísticos rurales.
