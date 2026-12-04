use vstd::prelude::*;

verus! {

type Graph = [[bool; 8]; 8];

spec fn path(graph: Graph, start: u32, goal: u32, steps: nat) -> bool
    decreases steps
{
    start == goal || (steps > 0 && exists |next: u32|
        next < 8 && graph[start as int][next as int]
            && path(graph, next, goal, (steps - 1) as nat))
}

fn reachable(graph: Graph, start: u32, goal: u32, steps: u32) -> (found: bool)
    requires start < 8, goal < 8
    ensures found == path(graph, start, goal, steps as nat)
    decreases steps
{
    if start == goal {
        return true;
    }
    if steps == 0 {
        return false;
    }
    let mut next = 0u32;
    let mut found = false;
    while next < 8
        invariant
            start < 8,
            goal < 8,
            steps > 0,
            next <= 8,
            found == (exists |candidate: u32| candidate < next
                && graph[start as int][candidate as int]
                && path(graph, candidate, goal, (steps - 1) as nat)),
        decreases 8 - next
    {
        if graph[start as usize][next as usize] {
            if reachable(graph, next, goal, steps - 1) {
                found = true;
            }
        }
        next += 1;
    }
    found
}

fn agregar_dependencia(graph: Graph, task: u32, prerequisite: u32)
    -> (result: (bool, Graph))
    requires task < 8, prerequisite < 8
    ensures
        result.0 == (!graph[task as int][prerequisite as int]
            && !path(graph, prerequisite, task, 7)),
        result.0 ==> result.1[task as int][prerequisite as int],
        result.0 ==> forall |row: int, column: int|
            0 <= row < 8 && 0 <= column < 8
                && (row != task as int || column != prerequisite as int)
                ==> #[trigger] result.1[row][column] == graph[row][column],
        !result.0 ==> result.1 == graph,
{
    if graph[task as usize][prerequisite as usize] || reachable(graph, prerequisite, task, 7) {
        return (false, graph);
    }
    let mut updated = graph;
    updated[task as usize][prerequisite as usize] = true;
    (true, updated)
}

}

fn main() -> Result<(), &'static str> {
    let inputs: Vec<String> = std::env::args().skip(1).collect();
    let [matrix, task, prerequisite] = inputs.as_slice() else {
        return Err("Se requieren una matriz y dos identificadores");
    };
    let task = task.parse::<u32>().map_err(|_| "Tarea inválida")?;
    let prerequisite = prerequisite.parse::<u32>().map_err(|_| "Prerrequisito inválido")?;
    if task >= 8 || prerequisite >= 8 || matrix.len() != 64 {
        return Err("Entrada fuera del modelo");
    }
    let mut graph = [[false; 8]; 8];
    for (index, value) in matrix.bytes().enumerate() {
        graph[index / 8][index % 8] = match value {
            b'0' => false,
            b'1' => true,
            _ => return Err("Matriz inválida"),
        };
    }
    let (accepted, updated) = agregar_dependencia(graph, task, prerequisite);
    let reason = if accepted {
        "accepted"
    } else if task == prerequisite {
        "self"
    } else if graph[task as usize][prerequisite as usize] {
        "duplicate"
    } else {
        "cycle"
    };
    let encoded: String = updated.iter().flatten()
        .map(|&edge| if edge { '1' } else { '0' })
        .collect();
    println!("{reason} {encoded}");
    Ok(())
}
