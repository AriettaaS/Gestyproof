# GestyProof — contrato de registro de dependencias

## Modelo

Cada tarea recibe un identificador entero de 0 a 7. Una matriz booleana de 8 × 8 representa las dependencias. La celda `G[a][b]` vale verdadero cuando la tarea A requiere que B se complete primero. Los identificadores que todavía no correspondan a tareas quedan aislados. La aplicación comprueba que ambas tareas estén registradas antes de llamar al núcleo.

Un camino de longitud cero conecta un vértice consigo mismo. Para vértices distintos, si existe un camino, también existe uno simple que usa como máximo siete aristas. Por eso basta buscar hasta siete pasos en este modelo.

## Operación agregar_dependencia(G, a, b)`

**Entradas válidas.** Los dos identificadores están entre 0 y 7. La operación recibe la matriz inicial y devuelve una decisión de aceptación y una matriz resultante.

**Decisión.** Se acepta si y solo si se cumplen ambas condiciones:

- `G[a][b]` es falso, por lo que la relación todavía no está registrada.
- No existe un camino de B a A en `G`. Esto incluye el caso A = B.

**Resultado al aceptar.** La celda `[a][b]` queda en verdadero. Cada una de las otras 63 celdas conserva su valor inicial.

**Resultado al rechazar.** Las 64 celdas conservan su valor inicial.

## Por qué se conserva un grafo sin ciclos

Si el grafo inicial es acíclico y después de una aceptación apareciera un ciclo, ese ciclo tendría que usar la nueva arista A → B. El resto del ciclo sería un camino de B a A, compuesto por aristas que ya existían. La condición de aceptación descarta precisamente ese camino. Si la solicitud se rechaza, el grafo conserva todas sus celdas.

Este argumento explica la conexión entre el contrato de la operación y el objetivo del proyecto. La salida de Verus se incorporará al informe cuando se ejecute la comprobación.

## Casos para revisar el contrato

| Estado inicial | Solicitud | Decisión esperada | Estado resultante |
| --- | --- | --- | --- |
| Sin aristas | Investigar → Planear | Aceptar | Se añade una arista |
| Investigar → Planear | Investigar → Planear | Rechazar duplicado | Un vínculo |
| Investigar → Planear | Planear → Investigar | Rechazar ciclo directo | Un vínculo |
| Investigar → Planear y Redactar → Investigar | Planear → Redactar | Rechazar ciclo indirecto | Dos vínculos |
| Sin aristas | Planear → Planear | Rechazar ciclo propio | Sin aristas |
