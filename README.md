# GestyProof

GestyProof registra dependencias entre tareas y rechaza las que cierran ciclos. La aplicación admite ocho tareas por sesión y empieza con tres tareas de ejemplo.

## Verificar y ejecutar en Windows

Se necesita Node.js, Verus con la versión de Rust que solicita su distribución y Visual Studio Build Tools con las herramientas de C++ y el SDK de Windows. Abre **Developer PowerShell for VS 2022** y entra en la carpeta del proyecto.

```powershell
verus proof/dependency.rs
verus --compile proof/dependency.rs -o dependency.exe
node server.mjs
```

Abre http://127.0.0.1:4173. Si Verus no figura en `PATH`, usa la ruta completa de `verus.exe` en las dos primeras órdenes.

Si ya compilaste `dependency.exe` y está junto a `server.mjs`, basta con ejecutar `node server.mjs`.

Para reproducir la demostración, registra Investigar → Planear y Redactar → Investigar. Luego intenta Planear → Redactar. Debe aparecer el rechazo y el contador debe permanecer en dos.

## Alcance de la prueba

El formulario envía la matriz de dependencias al servidor local. Este ejecuta el binario compilado de `proof/dependency.rs`, que invoca `agregar_dependencia`. El contrato cubre la decisión y la transformación de la matriz. La interfaz y el intercambio de datos quedan fuera del contrato.

La [intención](docs/01-intencion.md), el [contrato](docs/02-contrato.md), la [bitácora](docs/bitacora.md) y la [salida de Verus](docs/verus-output.txt) registran el avance.
La [salida de integración](docs/integration-output.txt) registra cinco solicitudes al servidor y el conteo resultante.
