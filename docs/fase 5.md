# Fase 5: Análisis Estadístico, Métricas de Éxito y Viabilidad

**Proyecto:** Raíces SV — Plataforma de reservas y experiencias para micronegocios de ecoturismo local  
**Stack:** Backend exclusivo en Rust (Axum), persistencia Apache CouchDB, cliente TypeScript/Vite (PWA offline-first)

---

## 5.1. Plan de Análisis de Datos

### 5.1.1. Instrumentación implementada

El backend en Rust incorpora middleware que registra, por cada petición HTTP:

- `requests`: número total de solicitudes procesadas.
- `errors`: cantidad de respuestas con estado 5xx.
- `latency_ms`: suma acumulada de las latencias observadas (en milisegundos).

Estas magnitudes se exponen a través del endpoint `GET /api/metrics` (protegido por clave administrativa) y se calculan de la siguiente forma:

$$
\text{latencia promedio} = \frac{\text{latency\_ms}}{\text{requests}}
$$

### 5.1.2. Métricas principales

| Magnitud                    | Símbolo | Unidad          | Fórmula / Definición                                      |
|----------------------------|---------|-----------------|-----------------------------------------------------------|
| Throughput                 | \( T \) | solicitudes/s   | \( T = \dfrac{N_{\text{exitosas}}}{t} \)                  |
| Tasa de error              | \( TE \) | %               | \( TE = \dfrac{E}{S} \times 100 \)                        |
| Latencia de sincronización | \( L_s \) | segundos        | \( L_s = t_f - t_r \)                                     |
| Integridad de cupos        | \( SO \) | reservas        | \( SO = \text{reservas confirmadas} - \text{capacidad} \) |

Donde:
- \( N_{\text{exitosas}} \): respuestas HTTP 2xx.
- \( t \): duración de la ventana de medición.
- \( E \): solicitudes fallidas.
- \( S \): total de solicitudes evaluadas.
- \( t_r \): instante de restablecimiento de la conectividad.
- \( t_f \): instante en que todas las solicitudes pendientes quedan confirmadas o reciben decisión definitiva.

### 5.1.3. Escenarios experimentales

| Código | Escenario                     | Condición de carga                          | Datos a recolectar                                      |
|--------|-------------------------------|---------------------------------------------|---------------------------------------------------------|
| C1     | Lectura estable               | 10 VUs, 30 s (`tests/carga.js`)             | Throughput, p50/p95/p99, tasa de error                  |
| C2     | Reservas concurrentes         | 10 VUs, 40 iteraciones (`tests/reservas.js`)| Éxitos, conflictos 409, sobreventa, duplicados          |
| C3     | Operación sin conexión        | Solicitudes creadas offline                 | Tamaño de cola IndexedDB, estado pendiente              |
| C4     | Recuperación                  | Reconexión tras desconexión controlada      | \( L_s \), solicitudes convergentes                     |
| C5     | Reintento de clave            | Misma `idempotency_key` enviada varias veces| Un solo efecto persistido                               |
| C6     | Envío concurrente de clave    | Varias peticiones simultáneas con misma clave| Ausencia de duplicados                                  |

### 5.1.4. Procedimiento estadístico

1. Ejecutar cada escenario en lotes independientes (mínimo 5 repeticiones válidas).
2. Registrar datos brutos (CSV/JSON) junto con commit Git, versión de imágenes Docker y estado del entorno.
3. Verificar normalidad de las distribuciones de latencia y throughput.
4. Aplicar:
   - **ANOVA** cuando se cumplan supuestos de normalidad y homogeneidad de varianzas.
   - **Prueba U de Mann-Whitney** (o Kruskal-Wallis) cuando los datos no sean normales.
5. Contrastar las hipótesis:

   - **H₀ (nula):** La arquitectura basada en backend en Rust, Apache CouchDB y cliente TypeScript **no mejora significativamente** el throughput ni reduce la tasa de fallos de sincronización frente a arquitecturas relacionales centralizadas tradicionales.
   - **H₁ (alternativa):** La arquitectura basada en backend en Rust, Apache CouchDB y cliente TypeScript **mejora significativamente** el throughput y reduce la tasa de fallos de sincronización frente a arquitecturas relacionales centralizadas tradicionales.

---

## 5.2. Matriz de Métricas de Éxito (Formato SMART)

| Métrica                          | Meta cuantitativa (SMART)                              | Instrumento de medición                  | Criterio de éxito          |
|----------------------------------|--------------------------------------------------------|------------------------------------------|----------------------------|
| Throughput                       | ≥ 10 documentos/s                                      | k6 + contador `requests`                 | \( T \geq 10 \)            |
| Latencia p95 (red estable)       | < 500 ms                                               | k6 `http_req_duration`                   | p95 < 500 ms               |
| Tasa de éxito de sincronización  | ≥ 95 %                                                 | \( N_{\text{exitosas}} / S \)            | ≥ 95 %                     |
| Tiempo de recuperación offline   | ≤ 10 s (lote definido)                                 | \( L_s = t_f - t_r \)                    | \( L_s \leq 10 \) s        |
| RAM del proceso backend          | < 512 MB                                               | Docker stats / cAdvisor                  | < 512 MB                   |
| Errores de sincronización        | < 5 %                                                  | Contador `errors` + tasa \( TE \)        | \( TE < 5\% \)             |
| Sobreventa de cupos              | 0 reservas por encima de capacidad                     | Comparación reservas vs capacidad        | \( SO \leq 0 \)            |
| Duplicados por idempotencia      | 0 registros duplicados por `idempotency_key`           | Lógica de reserva + consulta post-prueba | 0 duplicados               |

**Nota:** Los valores anteriores son **metas de diseño**, no resultados experimentales. Se obtendrán tras la ejecución sistemática de los escenarios C1–C6.

---

## 5.3. Análisis de Viabilidad y Resultados Esperados

### 5.3.1. Viabilidad técnica

La arquitectura implementada demuestra los siguientes elementos de viabilidad:

- **Control de concurrencia:** actualización optimista de documentos de cupo mediante revisiones (`_rev`) de CouchDB, con hasta 12 reintentos ante conflictos HTTP 409.
- **Idempotencia:** el campo `idempotency_key` garantiza que una misma solicitud no genere reservas duplicadas, incluso cuando se reenvía tras pérdida de confirmación HTTP.
- **Continuidad operativa offline:** el cliente almacena solicitudes pendientes en IndexedDB y las reenvía de forma secuencial al recuperar la conectividad.
- **Observabilidad:** endpoint `/api/metrics` y middleware de latencia permiten medir el comportamiento del proceso Rust sin herramientas externas.
- **Reproducibilidad:** despliegue completo mediante Docker Compose (CouchDB + API Rust + frontend + k6).

### 5.3.2. Viabilidad económica

- Todas las componentes del stack son de código abierto (Rust, Axum, Apache CouchDB, TypeScript/Vite, k6, Docker).
- No existen costos de licenciamiento de software privativo.
- La eficiencia de compilación de Rust y el modelo documental de CouchDB permiten operar servicios concurrentes en servidores de bajo costo.

### 5.3.3. Resultados esperados

Se espera demostrar que, bajo condiciones de red intermitente y carga concurrente controlada:

1. El throughput de la arquitectura propuesta es superior al de una implementación monolítica tradicional equivalente.
2. La tasa de errores de sincronización se mantiene por debajo del 5 %.
3. El tiempo de recuperación de la cola offline no supera los 10 segundos para lotes de tamaño controlado.
4. El consumo de memoria del proceso backend se mantiene por debajo de 512 MB.
5. No se produce sobreventa de cupos ni duplicados por reintentos.

Estos resultados permitirán rechazar o no rechazar la hipótesis nula (H₀) mediante las pruebas estadísticas definidas en la sección 5.1.4.

### 5.3.4. Limitaciones actuales del análisis

- No se ha implementado aún la arquitectura de referencia monolítica para la comparación directa.
- No se ha incorporado simulación de degradación de red (`tc`) en el entorno de laboratorio.
- Las métricas del endpoint `/api/metrics` corresponden únicamente al proceso Rust y no al sistema completo (CouchDB + red + cliente).

Estas limitaciones se resolverán en las ejecuciones experimentales posteriores antes de la redacción final del documento académico.

---

**Referencia de trazabilidad:**  
Contenido alineado con el desglose metodológico del proyecto (Fase 5) y con la instrumentación real del repositorio Raíces SV (backend Rust, scripts k6, endpoint de métricas y documentación de fases).
