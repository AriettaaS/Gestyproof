# GestyProof — bitácora de desarrollo

## 1. Caso de estudio e intención inicial

- El estudiante eligió el problema de gestionar tareas y prevenir dependencias circulares, y dio al proyecto el nombre GestyProof.
- El estudiante pidió comenzar en una carpeta nueva para documentar el desarrollo desde el primer entregable.
- El asistente propuso una aplicación web local con un máximo de ocho tareas por sesión. La propuesta figura en `01-intencion.md`.
- El estudiante confirmó que tomó la captura de la intención inicial. El archivo de imagen se incorporará cuando lo comparta.

## 2. Contrato escrito antes de la implementación

- El asistente redactó `02-contrato.md`. Además de la condición de aceptación, el contrato fija el efecto exacto sobre cada celda para comprobar que una operación aceptada conserva las demás relaciones.
- Propuesta para revisión del estudiante. Rechazar un duplicado con un mensaje explicativo o tratarlo como una solicitud exitosa que conserva el grafo. El contrato actual adopta el rechazo explícito planteado en la intención inicial. La respuesta del estudiante queda pendiente.

## 3. Primera ejecución de Verus

- Se implementó el núcleo en `proof/dependency.rs`. La función `reachable` busca caminos acotados y `agregar_dependencia` decide y devuelve el grafo resultante.
- Verus comprobó el archivo en Windows y devolvió `4 verified, 0 errors`. La salida se conserva en `verus-output.txt`.
- La conexión con la interfaz queda pendiente. La evidencia actual corresponde al núcleo Rust.

## 4. Implementación de la interfaz

- El formulario envía el grafo al servidor local y el servidor invoca el ejecutable del archivo Rust. El resultado controla tanto el mensaje como la lista de dependencias.
- Tras agregar el código de integración se ejecutó Verus de nuevo y se obtuvo `4 verified, 0 errors`. También se comprobó la sintaxis de ambos componentes JavaScript.
- La compilación llegó a la fase de enlace y falló porque Windows no encontró `link.exe`. La demostración completa en el navegador queda pendiente de compilar el ejecutable con las herramientas de C++.

## 5. Compilación e integración

- Se completó la compilación con el enlazador LLVM incluido en Rust y bibliotecas oficiales de Microsoft extraídas a una carpeta temporal. La compilación volvió a ejecutar Verus, con cuatro comprobaciones y cero errores.
- Se arrancó el servidor local, se comprobó que sirve la página y se enviaron cinco solicitudes al servidor real. Se observaron dos aceptaciones y tres rechazos (ciclo indirecto, dependencia propia y duplicado). En los tres rechazos se compararon las 64 celdas con la matriz de entrada.
- La ejecución se guardó en `integration-output.txt`. La captura de la interacción en el navegador se incorporará cuando el estudiante la comparta.
