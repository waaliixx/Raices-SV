# Fase 4: Desarrollo, Metrología e Instrumentación de Software

**Proyecto:** Raíces SV — Plataforma de reservas y experiencias para micronegocios de ecoturismo local  
**Asignatura:** Bases de Datos II — Universidad de El Salvador, Facultad Multidisciplinaria de Occidente  

## 4.1. Construcción del Artefacto de Software

El artefacto construido es una aplicación web progresiva (PWA) para la consulta de experiencias ecoturísticas y el registro de solicitudes de reserva. Su propósito es brindar continuidad operativa ante conectividad intermitente y evitar que solicitudes repetidas produzcan reservas duplicadas.

### 4.1.1. Arquitectura implementada

La arquitectura utiliza cinco componentes principales:

| Componente      | Tecnología                 | Función                                                            |
| Interfaz web    | TypeScript y Vite          | Catálogo, filtros, formulario de reservas y panel administrativo   |
| Cliente offline | Service Worker e IndexedDB | Caché de la interfaz y cola persistente de solicitudes pendientes  |
| API REST        | Rust y Axum                | Validación, administración de experiencias y arbitraje de reservas |
| Persistencia    | Apache CouchDB             | Almacenamiento documental de experiencias y cupos por fecha        |
| Contenedores    | Docker Compose             | Orquestación reproducible de la aplicación, API y base de datos    |

La comunicación sigue el flujo:

```text
Navegador PWA
  ├── Service Worker: caché de recursos
  ├── IndexedDB: solicitudes pendientes
  └── HTTP REST
       │
       ▼
API Rust/Axum
  ├── Validación y autenticación administrativa
  ├── Claves de idempotencia
  └── Control optimista de cupos
       │
       ▼
Apache CouchDB
  ├── Colección experiencias
  └── Colección cupos
```

El navegador conserva las solicitudes pendientes en la base `raices_offline_v1` y en el almacén de objetos `reservas`. La clave de IndexedDB es el campo `idempotency_key`, generado con `crypto.randomUUID()`. Esta clave permite identificar una operación al enviarla nuevamente al backend.

Cuando existe conexión, el cliente intenta enviar los elementos pendientes en orden secuencial. Si la operación se acepta, elimina el elemento de IndexedDB. Si la operación es rechazada por datos inválidos, fecha pasada o falta de cupo, también lo elimina porque ya recibió una decisión definitiva. Otros errores conservan la solicitud en la cola para un reintento posterior. Si no existe conexión, la solicitud permanece sin confirmar en el dispositivo.

### 4.1.2. Contrato de la API

| Operación          | Método y ruta                     | Propósito                                              |
| Estado del sistema | `GET /api/health`                 | Verificar si CouchDB responde                          |
| Catálogo           | `GET /api/experiences`            | Obtener experiencias disponibles                       |
| Crear experiencia  | `POST /api/experiences`           | Registrar una experiencia con clave administrativa     |
| Disponibilidad     | `GET /api/availability/:id/:date` | Consultar capacidad, cupos usados y cupos restantes    |
| Reservar           | `POST /api/reservations`          | Registrar o identificar idempotentemente una solicitud |
| Administración     | `GET /api/reservations`           | Obtener las reservas registradas                       |
| Metrología         | `GET /api/metrics`                | Consultar métricas internas del proceso API            |

En el registro de una reserva se valida la clave de idempotencia, la cantidad de personas, el nombre, el correo, la fecha y la experiencia. Una reserva se identifica por combinación de experiencia y fecha mediante un documento cuyo identificador tiene la forma `slot-{experience_id}-{date}`. El backend suma las personas registradas en ese documento y rechaza la operación si supera la capacidad.

CouchDB entrega una revisión `_rev` para cada documento. Cuando el backend intenta modificar un cupo que ya fue actualizado, CouchDB responde con conflicto HTTP `409`; el backend vuelve a leer el documento y reintenta hasta doce veces antes de devolver el estado de conflicto. Los límites implementados son una capacidad por experiencia y fecha, mientras que la corrección distribuida multi-nodo no forma parte del alcance actual.

### 4.1.3. Funcionalidades construidas

- Catálogo de seis experiencias demostrativas.
- Exploración, filtrado por categoría y selección de experiencias.
- Consulta de disponibilidad por experiencia y fecha.
- Registro de solicitudes desde el navegador.
- Persistencia local mediante IndexedDB.
- Reintento manual y automático al recuperar la conexión.
- Prevención de duplicados mediante clave de idempotencia.
- Control de cupos concurrentes con revisiones documentales y reintentos.
- Panel administrativo protegido por `ADMIN_KEY`.
- Alta de experiencias desde el panel administrativo.
- Visualización de solicitudes y métricas básicas.
- Empaquetado en contenedores Docker.
- Pruebas de carga con k6 para consultas y reservas concurrentes.

Los datos iniciales son ficticios y el sistema conserva datos personales en IndexedDB sin cifrado. El pago real, los usuarios con roles completos y el cifrado local quedan fuera del prototipo vigente.

## 4.2. Aplicación de Metrología de Software

La metrología de software consiste en definir magnitudes medibles, unidades, procedimientos de medición y criterios de calidad antes de interpretar los resultados. En este proyecto se distinguen las mediciones del backend, del navegador y de la red.

### 4.2.1. Magnitudes y unidades

| Magnitud               | Símbolo | Unidad        | Instrumentación                                  | Propósito                            |
| Solicitudes procesadas | `N`     | solicitudes   | Contador de k6 y middleware de Axum              | Medir volumen atendido                             |
| Throughput             | `T`     | solicitudes/s | `T = N / t`                                      | Medir capacidad de procesamiento                     |
| Latencia HTTP          | `L`     | ms            | k6 y contador del middleware                     | Medir tiempo de respuesta                            |
| Latencia promedio API  | `Lavg`  | ms            | Contador acumulado de Axum                       | Resumen interno por proceso                          |
| Errores 5xx            | `E5xx`  | respuestas    | Middleware de Axum                               | Medir fallos del servidor                             |
| Tasa de error          | `TE`    | %             | `TE = E / S × 100`                               | Comparar solicitudes fallidas frente al total |
| Uso de memoria         | `RAM`   | MiB o MB      | Monitoreo de contenedor                          | Estimar consumo de recursos                          |
| Uso de CPU             | `CPU`   | porcentaje    | Monitoreo de contenedor                          | Medir utilización durante la carga         |
| Tiempo de recuperación | `Ls`    | s             | Diferencia entre restablecimiento y confirmación | Medir sincronización offline               |
| Cupos excedidos        | `SO`    | reservaciones | Comparación confirmadas − capacidad              | Verificar integridad de cupos                  |
| Solicitudes duplicadas | `D`     | registros     | Conteo por clave de idempotencia                 | Verificar que cada clave tenga un efecto           |

### 4.2.2. Instrumentación implementada

El backend incorpora middleware que mide el tiempo transcurrido entre el inicio y la finalización de cada petición. Los contadores principales son:

- `requests`: número total de solicitudes procesadas por el proceso.
- `errors`: cantidad de respuestas con estado de servidor `5xx`.
- `latency_ms`: suma acumulada de las latencias observadas.

La ruta `GET /api/metrics` calcula la latencia promedio mediante:

```text
latencia_promedio = latency_ms / requests
```

La métrica se expone junto con una nota que limita su interpretación al proceso Rust actual. No representa automáticamente la latencia completa del sistema distribuido ni incluye una medición independiente del navegador, CouchDB o el sistema operativo.

El archivo `tests/carga.js` implementa una carga constante de diez usuarios virtuales durante treinta segundos contra `GET /api/experiences`. Sus umbrales propuestos son:

- tasa de respuestas fallidas menor a 5 %;
- percentil 95 de duración menor a 500 ms.

El archivo `tests/reservas.js` genera cuarenta iteraciones con diez usuarios virtuales. Cada iteración crea una clave única, una fecha futura y una solicitud de una persona para `ruta-flores`. Se aceptan como resultados esperados HTTP `200` o rechazo HTTP `409` por agotamiento de cupos.

Los valores anteriores son metas o umbrales de prueba, no resultados obtenidos. Antes de interpretar una ejecución deben registrarse la fecha, la duración, el estado del entorno y el volumen real procesado.

### 4.2.3. Métricas derivadas

**Throughput:**

$$
T = \frac{N_{exitosas}}{t}
$$

donde $N_{exitosas}$ es el número de respuestas HTTP `2xx` y $t$ es la duración estable de la ventana de medición.

**Tasa de error:**

$$
TE = \frac{E}{S} \times 100
$$

donde $E$ es el número de solicitudes que terminan en error y $S$ es el número total de solicitudes evaluadas.

**Latencia de sincronización:**

$$
L_s = t_f - t_r
$$

donde $t_r$ es el momento de restablecimiento de la conectividad y $t_f$ el momento en que todas las solicitudes pendientes quedan confirmadas o reciben una decisión definitiva.

**Integridad de cupos:**

$$
SO = reservas_{confirmadas} - capacidad
$$

El sistema cumple si $SO \leq 0$ y si no existen dos registros persistidos producidos por una misma clave de idempotencia.

### 4.2.4. Instrumentos adicionales recomendados

Además de los contadores existentes, una medición reproducible debe incorporar:

- k6 para carga concurrente y percentiles de latencia.
- Docker Stats o cAdvisor para CPU y memoria de contenedores.
- Capturas de CouchDB con `_id`, `_rev`, `_deleted` y registros de reservas.
- DevTools del navegador para comprobar Online/Offline y el estado de IndexedDB.
- Logs de Docker para errores de la API y de CouchDB.
- Archivos CSV o JSON por ejecución para conservar las mediciones brutas.
- Git para fijar el commit evaluado.

## 4.3. Recolección Sistemática de Datos

La recolección debe realizarse en ensayos controlados y conservar los datos originales antes de transformarlos en tablas o gráficos.

### 4.3.1. Variables observables

**Variables dependientes:** throughput, latencia p50/p95/p99, tasa de errores, latencia de sincronización, consumo de memoria, uso de CPU, conflictos HTTP `409`, sobreventa e duplicados.

**Variables independientes:** nivel de carga, tamaño del lote pendiente, duración de la desconexión, perfil de red y versión del software.

**Variables controladas:** equipo utilizado, versión de Docker, imágenes fijadas, commit del repositorio, semilla de datos, orden de ejecución, calentamiento previo y reinicio del estado entre ensayos.

### 4.3.2. Protocolo de ejecución

1. Registrar el equipo, el sistema operativo, la versión de Docker y el commit evaluado.
2. Registrar las versiones de CouchDB, Rust, Node.js, Vite y k6.
3. Reiniciar los contenedores y limpiar el volumen experimental de CouchDB e IndexedDB.
4. Inicializar un conjunto conocido de experiencias y cupos.
5. Ejecutar un calentamiento breve antes de la medición, sin mezclar sus datos con el experimento definitivo.
6. Ejecutar k6 con una carga y una duración previamente documentadas.
7. Guardar el resultado original de k6.
8. Consultar el estado de las rutas de salud, disponibilidad y reservas.
9. Exportar las métricas del endpoint `/api/metrics` al finalizar.
10. Capturar el consumo de CPU y RAM.
11. Registrar en una bitácora las fallas del entorno, reinicios o invalidaciones del ensayo.
12. Repetir el ensayo varias veces y conservar todos los resultados válidos e inválidos.

Una ejecución debe invalidarse si el entorno no cumplió el perfil definido, si un contenedor fue reiniciado durante la medición o si el generador de carga falló por sí mismo. La invalidación y su causa deben quedar registradas.

### 4.3.3. Escenarios de medición

| Código | Escenario                           | Carga o condición                              | Datos esperados                                 |
| C1     | Lectura estable                     | 10 usuarios virtuales, 30 s                    | Throughput, p95, p99 y tasa de errores                           |
| C2     | Reservas concurrentes               | 10 usuarios virtuales, 40 solicitudes          | Éxitos, conflictos, rechazos por cupo y sobreventa            |
| C3     | Operación sin conexión              | Solicitudes creadas con navegador offline      | Tamaño de cola, estado pendiente y resultado del reintento       |
| C4     | Recuperación                        | Reconexión después de una desconexión definida | Tiempo de sincronización y solicitudes convergentes |
| C5     | Reintento de una clave              | Misma clave enviada varias veces               | Un efecto persistido y respuesta consistente                     |
| C6     | Envío concurrente de la misma clave | Varias solicitudes simultáneamente             | Un efecto persistido y ausencia de duplicados                    |

El caso C1 se puede ejecutar con el script existente. El caso C2 utiliza `tests/reservas.js`. Los casos C3–C6 requieren automatización controlada del navegador y registro adicional del estado de IndexedDB.

### 4.3.4. Registro de cada ensayo

Cada ejecución debe tener al menos los siguientes campos:

| Campo                        | Ejemplo                          |
| ID del ensayo                | `C1-2026-11-23-001`              |
| Fecha y hora                 | `2026-11-23 15:30:00`            |
| Commit Git                   | ID completo del commit           |
| Escenariom                   | C1, C2, C3, etc.                 |
| Duración                     | Segundos                         |
| Usuarios virtuales           | 10                               |
| Solicitudes generadas        | 300                              |
| Solicitudes exitosas         | Número observado                 |
| Solicitudes fallidas         | Número observado                 |
| p50, p95 y p99               | Milisegundos                     |
| CPU promedio y máximo        | Porcentaje                       |
| RAM promedio y máxima        | MB                               |
| Solicitudes duplicadas       | Conteo                           |
| Reservas por encima del cupo | Conteo                           |
| Estado del ensayo            | Válido o inválido                |
| Observaciones                | Fallas, reinicios o desviaciones |

Los datos personales utilizados en las pruebas deben ser sintéticos. No deben emplearse nombres reales, correos reales ni datos de usuarios externos.

### 4.3.5. Respaldo y trazabilidad

La evidencia se conservará en una estructura reproducible:

```text
evidencia/
├── ensayos/
│   ├── C1-2026-11-23-001.json
│   ├── C2-2026-11-23-001.json
│   └── C3-2026-11-23-001.json
├── k6/
│   ├── carga.txt
│   └── reservas.txt
├── logs/
│   ├── api.log
│   └── couchdb.log
├── recursos/
│   ├── cpu.csv
│   └── ram.csv
└── manifiesto.json
```

El `manifiesto.json` debe identificar el commit, las imágenes Docker, las versiones de software, las semillas aleatorias, las condiciones de red y los scripts utilizados. Esto permite reproducir el ensayo y diferenciar una medición válida de una modificación posterior del software.

### 4.3.6. Validación previa a la interpretación

Antes de calcular promedios o elaborar conclusiones se comprobará:

- que el ensayo tenga fecha, commit y escenario identificados;
- que el volumen de solicitudes coincida con los registros brutos;
- que no existan reinicios no documentados;
- que la latencia se mida en la misma unidad;
- que las respuestas de reserva se clasifiquen como éxito, rechazo de negocio o error técnico;
- que los errores de red no se confundan con respuestas HTTP `409`;
- que los datos piloto no sean tratados como resultados definitivos;
- que los resultados nulos o desfavorables sean conservados y reportados.

### 4.3.7. Criterios de éxito instrumentados

Las metas indicadas en las fases de diseño son objetivos de aceptación y deben verificarse con resultados medidos:

| Indicador                 | Meta                                      | Tratamiento                                |
| Throughput estable        | 10 documentos/s o superior                | Meta a comparar con mediciones reales      |
| Latencia p95              | Menor a 500 ms con red estable            | Verificar en k6                            |
| Sincronización offline    | Al menos 95 % de solicitudes convergentes | Calcular sobre lotes controlados           |
| Recuperación              | Hasta 10 s en lotes definidos             | Medir desde el restablecimiento hasta la convergencia |
| Memoria del backend       | Menor a 512 MB                            | Monitorear el contenedor API               |
| Errores de sincronización | Menor a 5 %                               | Aplicar la definición sistemática de error |
| Integridad de cupos       | Cero reservas por encima de la capacidad  | Consultar el estado final                       |
| Duplicados                | Cero efectos por claves repetidas         | Comparar por `idempotency_key`                       |

Estas metas no se consideran cumplidas por la existencia del código o por una prueba aislada. Cada resultado requiere un conjunto de ensayos válidos, datos brutos trazables y una comparación con el criterio definido.

## 4.4. Síntesis de la Fase 4

Raíces SV cuenta con un artefacto funcional compuesto por PWA, IndexedDB, API Rust/Axum y CouchDB. El sistema implementa continuidad ante desconexiones, sincronización diferida, claves de idempotencia y control de cupos por revisión documental.

La instrumentación vigente incluye contadores de solicitudes, errores y latencia en el backend, además de scripts k6 para carga de lecturas y reservas. Para una recolección académicamente válida aún debe añadirse, cuando corresponda, automatización del navegador, medición de CPU y RAM, registro de perfiles de red y un repositorio experimental que conserve datos originales, manifiestos y condiciones de ejecución.

Los resultados deberán presentarse sin atribuir ventajas no demostradas. En particular, esta fase no establece que Rust sea más rápido que otra tecnología, ni que la combinación completa cumpla las metas de rendimiento; esas afirmaciones solo podrán hacerse después de repetir ensayos válidos y aplicar los criterios estadísticos definidos en la Fase 3.