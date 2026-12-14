// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Collection changes when memory is reclaimed, never what a program does:
//! every runnable fixture behaves the same when the collector runs at each
//! allocation, and work a program discards leaves neither code nor live heap.
//! workflow: next-pipeline-chirho/interpreter-space-chirho

use super::*;
use std::path::{Path, PathBuf};

/// Collect at every allocation, whatever the heap size.
const EVERY_ALLOCATION_CHIRHO: GcConfigChirho = GcConfigChirho {
    alloc_threshold_chirho: 1,
    min_heap_size_chirho: 0,
};

/// While the heap keeps every swept slot, a run that collects at each of more
/// allocations than this costs seconds, so larger fixtures are left out.
const STRESS_ALLOCATION_CAP_CHIRHO: u64 = 5_000;

/// The fixture folders that hold programs which run, beside some that are
/// refused before running.
const RUNNABLE_FOLDERS_CHIRHO: [&str; 7] = [
    "io_chirho/positive-chirho",
    "io_chirho/failure-chirho",
    "io_sequencing_chirho/positive-chirho",
    "io_sequencing_chirho/failure-chirho",
    "io_sequencing_chirho/scope-chirho",
    "data_patterns_chirho/integer-chirho",
    "prelude_exposure_chirho/wired-chirho",
];

/// What a run did, as a program's user could see it, and what it allocated.
#[derive(Debug, PartialEq)]
struct ObservedChirho {
    result_chirho: Result<(), (NextErrorKindChirho, String)>,
    output_chirho: String,
    steps_chirho: u64,
    allocations_chirho: u64,
}

/// The run of `core`, or `None` for a module that does not start, such as a
/// home module other fixtures import.
fn observe_chirho(
    core_chirho: CoreModuleChirho,
    collection_chirho: GcConfigChirho,
) -> Option<ObservedChirho> {
    let outcome_chirho =
        run_core_collecting_chirho(core_chirho, RunLimitsChirho::default(), collection_chirho)
            .ok()?;
    let machine_chirho = &outcome_chirho.machine_chirho;
    Some(ObservedChirho {
        result_chirho: outcome_chirho
            .result_chirho
            .map_err(|error_chirho| (error_chirho.kind_chirho, error_chirho.message_chirho)),
        output_chirho: machine_chirho.io_output_chirho.clone(),
        steps_chirho: machine_chirho.steps_chirho,
        allocations_chirho: machine_chirho.heap_chirho.alloc_count_chirho(),
    })
}

fn runnable_fixtures_chirho() -> Vec<PathBuf> {
    let root_chirho = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/next_chirho/fixtures_chirho");
    let mut paths_chirho: Vec<PathBuf> = RUNNABLE_FOLDERS_CHIRHO
        .iter()
        .flat_map(|folder_chirho| {
            std::fs::read_dir(root_chirho.join(folder_chirho))
                .unwrap_or_else(|error_chirho| panic!("{folder_chirho}: {error_chirho}"))
                .map(|entry_chirho| entry_chirho.unwrap().path())
                .filter(|path_chirho| {
                    path_chirho
                        .extension()
                        .is_some_and(|ext_chirho| ext_chirho == "hs")
                })
        })
        .collect();
    paths_chirho.sort();
    paths_chirho
}

#[test]
fn collecting_at_every_allocation_changes_no_outcome_chirho() {
    let mut compared_chirho = 0;
    for path_chirho in runnable_fixtures_chirho() {
        let Ok(core_chirho) = compile_source_file_chirho(&path_chirho) else {
            continue;
        };
        let Some(ordinary_chirho) = observe_chirho(core_chirho.clone(), GcConfigChirho::default())
        else {
            continue;
        };
        if ordinary_chirho.allocations_chirho > STRESS_ALLOCATION_CAP_CHIRHO {
            continue;
        }
        let stressed_chirho = observe_chirho(core_chirho, EVERY_ALLOCATION_CHIRHO);
        assert_eq!(
            stressed_chirho,
            Some(ordinary_chirho),
            "{}",
            path_chirho.display()
        );
        compared_chirho += 1;
    }
    // The 38 runnable fixtures under the cap: a program that stops running or
    // a moved folder fails here.
    assert!(
        compared_chirho >= 38,
        "compared only {compared_chirho} fixtures"
    );
}

fn fib_source_chirho(argument_chirho: u32) -> String {
    format!(
        "module Main where\nfib :: Int -> Int\nfib 0 = 0\nfib 1 = 1\nfib n = fib (n - 1) + fib (n - 2)\nmain :: IO ()\nmain = print (fib {argument_chirho})\n"
    )
}

/// `bench-chirho/fib40.hs` at two small sizes: the code table keeps the size
/// the lowering gave it, and the collector leaves a live set that does not
/// grow with the work. Run with `--nocapture` to see the counts.
#[test]
fn discarded_work_leaves_neither_code_nor_live_heap_chirho() {
    let mut measured_chirho = Vec::new();
    for (argument_chirho, expected_chirho) in [(14, "377\n"), (18, "2584\n")] {
        let outcome_chirho =
            run_main_chirho(&fib_source_chirho(argument_chirho), Default::default())
                .unwrap_or_else(|error_chirho| panic!("fib {argument_chirho}: {error_chirho:?}"));
        outcome_chirho.result_chirho.unwrap();
        let machine_chirho = outcome_chirho.machine_chirho;
        assert_eq!(machine_chirho.io_output_chirho, expected_chirho);
        let live_chirho = machine_chirho
            .last_gc_stats_chirho
            .as_ref()
            .map(|stats_chirho| stats_chirho.live_count_chirho)
            .expect("fib collected");
        eprintln!(
            "fib {argument_chirho}: steps={} code={} allocations={} collections={} live_after_last={live_chirho}",
            machine_chirho.steps_chirho,
            machine_chirho.code_table_chirho.len(),
            machine_chirho.heap_chirho.alloc_count_chirho(),
            machine_chirho.gc_state_chirho.cycle_count_chirho(),
        );
        measured_chirho.push((
            machine_chirho.code_table_chirho.len(),
            live_chirho,
            machine_chirho.heap_chirho.alloc_count_chirho(),
        ));
    }
    let [
        (small_code_chirho, small_live_chirho, _),
        (large_code_chirho, large_live_chirho, large_allocations_chirho),
    ] = measured_chirho[..]
    else {
        unreachable!("two sizes");
    };
    assert_eq!(
        large_code_chirho, small_code_chirho,
        "the code table grew with the work"
    );
    // What stays live is bounded by the recursion depth, which grows 18/14
    // while the work grows almost sevenfold.
    assert!(
        large_live_chirho < 2 * small_live_chirho,
        "the live set grew with the work: {small_live_chirho} then {large_live_chirho}"
    );
    assert!((large_live_chirho as u64) * 20 < large_allocations_chirho);
}
