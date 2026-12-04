# GestyProof — intención del proyecto

Fecha de inicio: 4 de diciembre de 2026  
Curso: Tópicos Avanzados en Ingeniería de Software, UNSA, 2026-B

## Problema

Una persona que organiza un proyecto necesita registrar qué tareas deben completarse antes que otras. Si una tarea termina dependiendo de sí misma a través de una cadena de prerrequisitos, el orden de trabajo se vuelve imposible para las tareas de esa cadena.

## Alcance propuesto

Una aplicación web local permite crear tareas, elegir una tarea y su prerrequisito, registrar la relación y consultar las dependencias actuales. Los datos duran una sesión. Para la primera versión se propone un máximo de ocho tareas, de modo que el tamaño del grafo quede explícito en el contrato y en la interfaz.

## Reglas que debe cumplir la operación

1. Una dependencia `A → B` significa que A necesita que B se complete primero.
2. Solo se pueden vincular tareas registradas.
3. La aplicación rechaza una dependencia propia, una dependencia duplicada y cualquier dependencia que cierre un ciclo con las relaciones existentes.
4. Si la dependencia es válida, la aplicación la agrega y conserva todas las relaciones anteriores.
5. Si la dependencia se rechaza, la lista de relaciones permanece igual y la interfaz indica el motivo.

## Escenario de demostración

| Solicitud | Resultado esperado | Dependencias después del intento |
| --- | --- | --- |
| Investigar → Planear | Aceptada | 1 |
| Redactar → Investigar | Aceptada | 2 |
| Planear → Redactar | Rechazada por ciclo | 2 |

El tercer intento cerraría la cadena Planear → Redactar → Investigar → Planear. Desde el prerrequisito propuesto (Redactar) ya existe un camino a la tarea seleccionada (Planear).

## Evidencia prevista

- Primera etapa. Conservar esta intención antes de implementar la aplicación.
- Contrato. Expresar qué se acepta, qué se agrega y qué queda igual cuando se rechaza.
- Verificación. Ejecutar Verus sobre la función que decide y aplica el cambio y conservar su salida real.
- Aplicación. Conectar esa función con el formulario y probar el caso de demostración. Registrar también la evidencia de integración y las partes que quedan fuera del contrato formal.
