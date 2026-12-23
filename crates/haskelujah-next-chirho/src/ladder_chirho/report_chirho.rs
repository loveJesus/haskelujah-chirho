// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The ladder as text: one line per row, one line per module, and the totals with the
//! refusals ranked by the rows they hold.
//! workflow: next-pipeline-chirho/library-ladder-chirho

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::{LadderChirho, LevelChirho, RowChirho};

/// The most refusals the summary lists. The table has every one.
const SUMMARY_REFUSALS_CHIRHO: usize = 40;

/// One refusal and the rows it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockerChirho {
    pub refusal_chirho: String,
    /// The rows the compiler refuses with it.
    pub own_chirho: usize,
    /// The rows that wait for those.
    pub waiting_chirho: usize,
}

fn counts_chirho<'a>(rows_chirho: impl Iterator<Item = &'a RowChirho>) -> [usize; 5] {
    let mut counts_chirho = [0; 5];
    for row_chirho in rows_chirho {
        counts_chirho[row_chirho.level_chirho as usize] += 1;
    }
    counts_chirho
}

impl LadderChirho {
    /// The refusals, the one that holds the most rows first. A row with several counts for
    /// each of them, so the counts say how many rows gain from a refusal's end and do not
    /// add up to the rows.
    pub fn blockers_chirho(&self) -> Vec<BlockerChirho> {
        let mut held_chirho: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for row_chirho in &self.rows_chirho {
            for refusal_chirho in &row_chirho.refusals_chirho {
                held_chirho.entry(refusal_chirho).or_default().0 += 1;
            }
            for refusal_chirho in &row_chirho.waits_on_chirho {
                held_chirho.entry(refusal_chirho).or_default().1 += 1;
            }
        }
        let mut blockers_chirho: Vec<BlockerChirho> = held_chirho
            .into_iter()
            .map(
                |(refusal_chirho, (own_chirho, waiting_chirho))| BlockerChirho {
                    refusal_chirho: refusal_chirho.to_owned(),
                    own_chirho,
                    waiting_chirho,
                },
            )
            .collect();
        blockers_chirho.sort_by(|left_chirho, right_chirho| {
            (right_chirho.own_chirho + right_chirho.waiting_chirho)
                .cmp(&(left_chirho.own_chirho + left_chirho.waiting_chirho))
                .then_with(|| left_chirho.refusal_chirho.cmp(&right_chirho.refusal_chirho))
        });
        blockers_chirho
    }

    /// One line per row, tabs between its fields: package, module, kind, declaration, the
    /// file a line marker names for it (empty with none), line, level, the row's own
    /// refusals and the refusals it waits for.
    pub fn table_chirho(&self) -> String {
        let mut table_chirho = String::from(
            "package\tmodule\tkind\tdeclaration\tfile\tline\tlevel\trefused\twaits for\n",
        );
        for row_chirho in &self.rows_chirho {
            let _ = writeln!(
                table_chirho,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                row_chirho.package_chirho,
                row_chirho.module_chirho,
                row_chirho.kind_chirho.word_chirho(),
                row_chirho.declaration_chirho,
                // A name is kept to one field and one line of the table.
                row_chirho
                    .file_chirho
                    .as_deref()
                    .unwrap_or("")
                    .replace(['\t', '\n', '\r'], " "),
                row_chirho.line_chirho,
                row_chirho.level_chirho.word_chirho(),
                row_chirho.refusals_chirho.join(" | "),
                row_chirho.waits_on_chirho.join(" | "),
            );
        }
        table_chirho
    }

    /// One line per module, tabs between its fields: package, module, its rows, and how many
    /// of them are at each level.
    pub fn modules_chirho(&self) -> String {
        let mut modules_chirho = String::from("package\tmodule\trows");
        for level_chirho in LevelChirho::ALL_CHIRHO {
            let _ = write!(modules_chirho, "\t{}", level_chirho.word_chirho());
        }
        modules_chirho.push('\n');
        let mut start_chirho = 0;
        while start_chirho < self.rows_chirho.len() {
            let first_chirho = &self.rows_chirho[start_chirho];
            let length_chirho = self.rows_chirho[start_chirho..]
                .iter()
                .take_while(|row_chirho| {
                    row_chirho.package_chirho == first_chirho.package_chirho
                        && row_chirho.module_chirho == first_chirho.module_chirho
                })
                .count();
            let rows_chirho = &self.rows_chirho[start_chirho..start_chirho + length_chirho];
            let _ = write!(
                modules_chirho,
                "{}\t{}\t{}",
                first_chirho.package_chirho,
                first_chirho.module_chirho,
                rows_chirho.len()
            );
            for count_chirho in counts_chirho(rows_chirho.iter()) {
                let _ = write!(modules_chirho, "\t{count_chirho}");
            }
            modules_chirho.push('\n');
            start_chirho += length_chirho;
        }
        modules_chirho
    }

    /// The totals: rows at each level, for all three packages and for each, and the refusals
    /// that hold the most rows.
    pub fn summary_chirho(&self) -> String {
        let mut summary_chirho = String::new();
        let modules_chirho = self.modules_chirho().lines().count().saturating_sub(1);
        let _ = writeln!(
            summary_chirho,
            "library ladder: ghc-internal, ghc-prim and base of GHC 9.14.1 for {}",
            self.target_chirho
        );
        let _ = writeln!(
            summary_chirho,
            "{} rows in {modules_chirho} modules\n",
            self.rows_chirho.len()
        );
        let _ = write!(summary_chirho, "{:<14}", "");
        for level_chirho in LevelChirho::ALL_CHIRHO {
            let _ = write!(summary_chirho, "{:>9}", level_chirho.word_chirho());
        }
        summary_chirho.push('\n');
        let mut packages_chirho: Vec<&str> = Vec::new();
        for row_chirho in &self.rows_chirho {
            if !packages_chirho.contains(&row_chirho.package_chirho) {
                packages_chirho.push(row_chirho.package_chirho);
            }
        }
        let mut line_chirho = |name_chirho: &str, counts_chirho: [usize; 5]| {
            let _ = write!(summary_chirho, "{name_chirho:<14}");
            for count_chirho in counts_chirho {
                let _ = write!(summary_chirho, "{count_chirho:>9}");
            }
            summary_chirho.push('\n');
        };
        line_chirho("all", counts_chirho(self.rows_chirho.iter()));
        for package_chirho in packages_chirho {
            line_chirho(
                package_chirho,
                counts_chirho(
                    self.rows_chirho
                        .iter()
                        .filter(|row_chirho| row_chirho.package_chirho == package_chirho),
                ),
            );
        }
        let blockers_chirho = self.blockers_chirho();
        let _ = writeln!(
            summary_chirho,
            "\nwhat holds rows back, {} refusals in all, the {} that hold the most:",
            blockers_chirho.len(),
            blockers_chirho.len().min(SUMMARY_REFUSALS_CHIRHO)
        );
        let _ = writeln!(summary_chirho, "{:>8}{:>9}  refusal", "refused", "waiting");
        for blocker_chirho in blockers_chirho.iter().take(SUMMARY_REFUSALS_CHIRHO) {
            let _ = writeln!(
                summary_chirho,
                "{:>8}{:>9}  {}",
                blocker_chirho.own_chirho,
                blocker_chirho.waiting_chirho,
                blocker_chirho.refusal_chirho
            );
        }
        summary_chirho
    }
}
