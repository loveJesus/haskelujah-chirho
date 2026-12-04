// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! Checker work grows with the module, not with the square of it.
//! Each group below leaves one Wanted unsolved until module-end defaulting, which is
//! the case a per-group rescan of every Wanted made quadratic.

use super::check_source_chirho;

const HEADER_CHIRHO: &str = "{-# LANGUAGE NoImplicitPrelude #-}
module ScalingChirho where
import GHC.Internal.Num (Num(..))
data TChirho = TChirho
instance Num TChirho where
  (+) _ _ = TChirho
  (*) _ _ = TChirho
  negate xChirho = xChirho
  abs xChirho = xChirho
  signum xChirho = xChirho
  fromInteger _ = TChirho
";

/// Three bindings per group: a restricted constant whose `Num` Wanted waits for
/// defaulting, a function that generalizes its `Num` Wanted, and an instance-solved use.
fn generated_chirho(groups_chirho: usize) -> String {
    let mut source_chirho = String::from(HEADER_CHIRHO);
    for index_chirho in 0..groups_chirho {
        source_chirho.push_str(&format!(
            "constant{index_chirho}Chirho = 1\n\
             plus{index_chirho}Chirho xChirho = xChirho + 1\n\
             use{index_chirho}Chirho = plus{index_chirho}Chirho TChirho\n"
        ));
    }
    source_chirho
}

/// Wanted examinations and arena allocations for a module of `groups_chirho` groups.
fn work_chirho(groups_chirho: usize) -> (u64, usize) {
    let checked_chirho = check_source_chirho(&generated_chirho(groups_chirho)).unwrap();
    (
        checked_chirho
            .solver_chirho
            .dictionary_examinations_chirho(),
        checked_chirho
            .solver_chirho
            .arena_chirho
            .allocation_count_chirho(),
    )
}

#[test]
fn each_added_group_costs_the_same_number_of_wanted_examinations_chirho() {
    let (first_chirho, _) = work_chirho(100);
    let (second_chirho, _) = work_chirho(200);
    let (third_chirho, _) = work_chirho(300);
    assert!(second_chirho > first_chirho);
    assert_eq!(second_chirho - first_chirho, third_chirho - second_chirho);
}

#[test]
fn a_module_of_two_thousand_bindings_checks_within_a_linear_allocation_budget_chirho() {
    let (small_examinations_chirho, small_allocations_chirho) = work_chirho(175);
    let (large_examinations_chirho, large_allocations_chirho) = work_chirho(700);
    // Four times the bindings: 525 against 2,100. A rescan per group costs sixteen times.
    assert!(
        large_allocations_chirho < 5 * small_allocations_chirho,
        "allocations grew from {small_allocations_chirho} to {large_allocations_chirho}"
    );
    assert!(
        large_examinations_chirho < 5 * small_examinations_chirho,
        "examinations grew from {small_examinations_chirho} to {large_examinations_chirho}"
    );
}
