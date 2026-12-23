// For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life. — John 3:16 (KJV)

//! The LALR(1) automaton of a grammar. Lookaheads are found as DeRemer and Pennello do:
//! from the tokens that can follow each step over a nonterminal. Conflicts and default
//! actions follow Happy, which makes GHC's parser: the default action of a state decides
//! where a parse error is noticed, and GHC's layout rule leans on that.

use std::collections::{BTreeMap, HashMap};

use crate::grammar_chirho::{GrammarChirho, SymbolChirho};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ActionChirho {
    ShiftChirho(usize),
    ReduceChirho(usize),
    AcceptChirho,
}

pub struct StateChirho {
    /// By terminal. Entries that say what the default says are left out.
    pub actions_chirho: BTreeMap<usize, ActionChirho>,
    /// The production reduced when a token has no entry.
    pub default_chirho: Option<usize>,
    /// By nonterminal.
    pub gotos_chirho: BTreeMap<usize, usize>,
}

pub struct TablesChirho {
    pub states_chirho: Vec<StateChirho>,
    /// The first state of each start symbol.
    pub starts_chirho: Vec<usize>,
}

/// A set of terminals.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
struct TerminalSetChirho([u64; 4]);

impl TerminalSetChirho {
    fn insert_chirho(&mut self, terminal_chirho: usize) {
        self.0[terminal_chirho / 64] |= 1 << (terminal_chirho % 64);
    }

    fn contains_chirho(&self, terminal_chirho: usize) -> bool {
        self.0[terminal_chirho / 64] & (1 << (terminal_chirho % 64)) != 0
    }

    fn add_all_chirho(&mut self, other_chirho: &Self) -> bool {
        let before_chirho = *self;
        for (word_chirho, more_chirho) in self.0.iter_mut().zip(other_chirho.0) {
            *word_chirho |= more_chirho;
        }
        *self != before_chirho
    }
}

/// A production and how many of its symbols have been read. Productions past those of the
/// grammar are the ones added for the start symbols.
type ItemChirho = (usize, usize);

struct KernelStateChirho {
    items_chirho: Vec<ItemChirho>,
    moves_chirho: BTreeMap<SymbolChirho, usize>,
    /// Productions read to their end here.
    complete_chirho: Vec<usize>,
}

struct BuilderChirho<'a> {
    grammar_chirho: &'a GrammarChirho,
    /// The productions of each nonterminal.
    of_chirho: Vec<Vec<usize>>,
    /// The nonterminals that can stand first in each nonterminal, itself among them.
    first_chirho: Vec<Vec<usize>>,
    nullable_chirho: Vec<bool>,
    states_chirho: Vec<KernelStateChirho>,
}

impl<'a> BuilderChirho<'a> {
    fn new_chirho(grammar_chirho: &'a GrammarChirho) -> Self {
        let count_chirho = grammar_chirho.nonterminals_chirho.len();
        let mut of_chirho = vec![Vec::new(); count_chirho];
        for (index_chirho, production_chirho) in
            grammar_chirho.productions_chirho.iter().enumerate()
        {
            of_chirho[production_chirho.left_chirho].push(index_chirho);
        }
        let mut nullable_chirho = vec![false; count_chirho];
        loop {
            let mut changed_chirho = false;
            for production_chirho in &grammar_chirho.productions_chirho {
                let empty_chirho = production_chirho.right_chirho.iter().all(|symbol_chirho| {
                    matches!(symbol_chirho, SymbolChirho::NonterminalChirho(index_chirho)
                        if nullable_chirho[*index_chirho])
                });
                if empty_chirho && !nullable_chirho[production_chirho.left_chirho] {
                    nullable_chirho[production_chirho.left_chirho] = true;
                    changed_chirho = true;
                }
            }
            if !changed_chirho {
                break;
            }
        }
        let first_chirho = (0..count_chirho)
            .map(|start_chirho| {
                let mut found_chirho = vec![start_chirho];
                let mut done_chirho = 0;
                while done_chirho < found_chirho.len() {
                    for production_chirho in &of_chirho[found_chirho[done_chirho]] {
                        if let Some(SymbolChirho::NonterminalChirho(next_chirho)) = grammar_chirho
                            .productions_chirho[*production_chirho]
                            .right_chirho
                            .first()
                            && !found_chirho.contains(next_chirho)
                        {
                            found_chirho.push(*next_chirho);
                        }
                    }
                    done_chirho += 1;
                }
                found_chirho
            })
            .collect();
        Self {
            grammar_chirho,
            of_chirho,
            first_chirho,
            nullable_chirho,
            states_chirho: Vec::new(),
        }
    }

    fn right_chirho(&self, production_chirho: usize) -> Vec<SymbolChirho> {
        match self
            .grammar_chirho
            .productions_chirho
            .get(production_chirho)
        {
            Some(production_chirho) => production_chirho.right_chirho.clone(),
            None => {
                let start_chirho = production_chirho - self.grammar_chirho.productions_chirho.len();
                vec![SymbolChirho::NonterminalChirho(
                    self.grammar_chirho.starts_chirho[start_chirho].nonterminal_chirho,
                )]
            }
        }
    }

    fn after_dot_chirho(
        &self,
        (production_chirho, dot_chirho): ItemChirho,
    ) -> Option<SymbolChirho> {
        match self
            .grammar_chirho
            .productions_chirho
            .get(production_chirho)
        {
            Some(production_chirho) => production_chirho.right_chirho.get(dot_chirho).copied(),
            None => self
                .right_chirho(production_chirho)
                .get(dot_chirho)
                .copied(),
        }
    }

    /// The states and the steps between them.
    fn states_chirho(&mut self) {
        let mut known_chirho: HashMap<Vec<ItemChirho>, usize> = HashMap::new();
        for start_chirho in 0..self.grammar_chirho.starts_chirho.len() {
            let kernel_chirho = vec![(
                self.grammar_chirho.productions_chirho.len() + start_chirho,
                0,
            )];
            known_chirho.insert(kernel_chirho.clone(), start_chirho);
            self.states_chirho.push(KernelStateChirho {
                items_chirho: kernel_chirho,
                moves_chirho: BTreeMap::new(),
                complete_chirho: Vec::new(),
            });
        }
        let mut done_chirho = 0;
        while done_chirho < self.states_chirho.len() {
            let mut moves_chirho: BTreeMap<SymbolChirho, Vec<ItemChirho>> = BTreeMap::new();
            let mut complete_chirho = Vec::new();
            let mut opened_chirho = vec![false; self.of_chirho.len()];
            let kernel_chirho = self.states_chirho[done_chirho].items_chirho.clone();
            let mut item_chirho =
                |builder_chirho: &Self, item_chirho: ItemChirho| match builder_chirho
                    .after_dot_chirho(item_chirho)
                {
                    Some(symbol_chirho) => {
                        moves_chirho
                            .entry(symbol_chirho)
                            .or_default()
                            .push((item_chirho.0, item_chirho.1 + 1));
                    }
                    None => complete_chirho.push(item_chirho.0),
                };
            for kernel_item_chirho in &kernel_chirho {
                item_chirho(self, *kernel_item_chirho);
                if let Some(SymbolChirho::NonterminalChirho(next_chirho)) =
                    self.after_dot_chirho(*kernel_item_chirho)
                {
                    for nonterminal_chirho in &self.first_chirho[next_chirho] {
                        if !std::mem::replace(&mut opened_chirho[*nonterminal_chirho], true) {
                            for production_chirho in &self.of_chirho[*nonterminal_chirho] {
                                item_chirho(self, (*production_chirho, 0));
                            }
                        }
                    }
                }
            }
            let mut targets_chirho = BTreeMap::new();
            for (symbol_chirho, mut items_chirho) in moves_chirho {
                items_chirho.sort_unstable();
                let next_chirho = self.states_chirho.len();
                let target_chirho = *known_chirho
                    .entry(items_chirho.clone())
                    .or_insert(next_chirho);
                if target_chirho == next_chirho {
                    self.states_chirho.push(KernelStateChirho {
                        items_chirho,
                        moves_chirho: BTreeMap::new(),
                        complete_chirho: Vec::new(),
                    });
                }
                targets_chirho.insert(symbol_chirho, target_chirho);
            }
            self.states_chirho[done_chirho].moves_chirho = targets_chirho;
            self.states_chirho[done_chirho].complete_chirho = complete_chirho;
            done_chirho += 1;
        }
    }

    /// The lookaheads of every production a state can reduce.
    fn lookaheads_chirho(&self) -> HashMap<(usize, usize), TerminalSetChirho> {
        // Every step over a nonterminal.
        let mut steps_chirho = Vec::new();
        let mut step_indices_chirho = HashMap::new();
        for (state_chirho, kernel_chirho) in self.states_chirho.iter().enumerate() {
            for (symbol_chirho, target_chirho) in &kernel_chirho.moves_chirho {
                if let SymbolChirho::NonterminalChirho(nonterminal_chirho) = symbol_chirho {
                    step_indices_chirho
                        .insert((state_chirho, *nonterminal_chirho), steps_chirho.len());
                    steps_chirho.push((state_chirho, *nonterminal_chirho, *target_chirho));
                }
            }
        }
        let starts_chirho = &self.grammar_chirho.starts_chirho;
        // `DR` and `reads`.
        let mut follow_chirho = vec![TerminalSetChirho::default(); steps_chirho.len()];
        let mut edges_chirho: Vec<Vec<usize>> = vec![Vec::new(); steps_chirho.len()];
        for (index_chirho, (state_chirho, nonterminal_chirho, target_chirho)) in
            steps_chirho.iter().enumerate()
        {
            for symbol_chirho in self.states_chirho[*target_chirho].moves_chirho.keys() {
                match symbol_chirho {
                    SymbolChirho::TerminalChirho(terminal_chirho) => {
                        follow_chirho[index_chirho].insert_chirho(*terminal_chirho);
                    }
                    SymbolChirho::NonterminalChirho(next_chirho)
                        if self.nullable_chirho[*next_chirho] =>
                    {
                        edges_chirho[index_chirho]
                            .push(step_indices_chirho[&(*target_chirho, *next_chirho)]);
                    }
                    SymbolChirho::NonterminalChirho(_) => {}
                }
            }
            if let Some(start_chirho) = starts_chirho.get(*state_chirho)
                && start_chirho.nonterminal_chirho == *nonterminal_chirho
            {
                follow_chirho[index_chirho].insert_chirho(if start_chirho.partial_chirho {
                    GrammarChirho::ERROR_CHIRHO
                } else {
                    self.grammar_chirho.end_chirho()
                });
            }
        }
        close_chirho(&mut follow_chirho, &edges_chirho);
        // `includes` and `lookback`.
        let mut includes_chirho: Vec<Vec<usize>> = vec![Vec::new(); steps_chirho.len()];
        let mut lookback_chirho: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
        for (index_chirho, (state_chirho, nonterminal_chirho, _)) in steps_chirho.iter().enumerate()
        {
            for production_chirho in &self.of_chirho[*nonterminal_chirho] {
                let right_chirho =
                    &self.grammar_chirho.productions_chirho[*production_chirho].right_chirho;
                let mut at_chirho = *state_chirho;
                for (position_chirho, symbol_chirho) in right_chirho.iter().enumerate() {
                    if let SymbolChirho::NonterminalChirho(next_chirho) = symbol_chirho
                        && right_chirho[position_chirho + 1..]
                            .iter()
                            .all(|rest_chirho| {
                                matches!(rest_chirho, SymbolChirho::NonterminalChirho(rest_chirho)
                                if self.nullable_chirho[*rest_chirho])
                            })
                    {
                        includes_chirho[step_indices_chirho[&(at_chirho, *next_chirho)]]
                            .push(index_chirho);
                    }
                    at_chirho = self.states_chirho[at_chirho].moves_chirho[symbol_chirho];
                }
                lookback_chirho
                    .entry((at_chirho, *production_chirho))
                    .or_default()
                    .push(index_chirho);
            }
        }
        close_chirho(&mut follow_chirho, &includes_chirho);
        lookback_chirho
            .into_iter()
            .map(|(key_chirho, indices_chirho)| {
                let mut set_chirho = TerminalSetChirho::default();
                for index_chirho in indices_chirho {
                    set_chirho.add_all_chirho(&follow_chirho[index_chirho]);
                }
                (key_chirho, set_chirho)
            })
            .collect()
    }

    fn table_chirho(&self) -> Result<TablesChirho, String> {
        let lookaheads_chirho = self.lookaheads_chirho();
        let grammar_chirho = self.grammar_chirho;
        let mut conflicts_chirho = Vec::new();
        let mut states_chirho = Vec::new();
        for (index_chirho, kernel_chirho) in self.states_chirho.iter().enumerate() {
            let mut actions_chirho = BTreeMap::new();
            let mut gotos_chirho = BTreeMap::new();
            for (symbol_chirho, target_chirho) in &kernel_chirho.moves_chirho {
                match symbol_chirho {
                    SymbolChirho::TerminalChirho(terminal_chirho) => {
                        actions_chirho
                            .insert(*terminal_chirho, ActionChirho::ShiftChirho(*target_chirho));
                    }
                    SymbolChirho::NonterminalChirho(nonterminal_chirho) => {
                        gotos_chirho.insert(*nonterminal_chirho, *target_chirho);
                    }
                }
            }
            let mut reductions_chirho: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
            for production_chirho in &kernel_chirho.complete_chirho {
                if let Some(start_chirho) =
                    production_chirho.checked_sub(grammar_chirho.productions_chirho.len())
                {
                    let terminal_chirho =
                        if grammar_chirho.starts_chirho[start_chirho].partial_chirho {
                            GrammarChirho::ERROR_CHIRHO
                        } else {
                            grammar_chirho.end_chirho()
                        };
                    actions_chirho.insert(terminal_chirho, ActionChirho::AcceptChirho);
                    continue;
                }
                let set_chirho = &lookaheads_chirho[&(index_chirho, *production_chirho)];
                for terminal_chirho in 0..grammar_chirho.terminals_chirho.len() {
                    if set_chirho.contains_chirho(terminal_chirho) {
                        reductions_chirho
                            .entry(terminal_chirho)
                            .or_default()
                            .push(*production_chirho);
                    }
                }
            }
            for (terminal_chirho, productions_chirho) in reductions_chirho {
                // `%shift` gives a reduction the lowest precedence there is.
                let firm_chirho: Vec<usize> = productions_chirho
                    .iter()
                    .copied()
                    .filter(|production_chirho| {
                        !grammar_chirho.productions_chirho[*production_chirho].shift_chirho
                    })
                    .collect();
                let shifted_chirho = actions_chirho.contains_key(&terminal_chirho);
                let chosen_chirho = if shifted_chirho {
                    None
                } else {
                    firm_chirho.first().or(productions_chirho.first())
                };
                let clear_chirho = if shifted_chirho {
                    firm_chirho.is_empty()
                } else {
                    firm_chirho.len() == 1 || productions_chirho.len() == 1
                };
                if !clear_chirho {
                    conflicts_chirho.push(self.conflict_chirho(
                        index_chirho,
                        terminal_chirho,
                        shifted_chirho,
                        &productions_chirho,
                    ));
                }
                if let Some(production_chirho) = chosen_chirho {
                    actions_chirho.insert(
                        terminal_chirho,
                        ActionChirho::ReduceChirho(*production_chirho),
                    );
                }
            }
            // Happy's `getDefault`.
            let default_chirho = match actions_chirho.get(&GrammarChirho::ERROR_CHIRHO) {
                Some(ActionChirho::ReduceChirho(production_chirho)) => Some(*production_chirho),
                Some(_) => None,
                None => actions_chirho
                    .values()
                    .find_map(|action_chirho| match action_chirho {
                        ActionChirho::ReduceChirho(production_chirho) => Some(*production_chirho),
                        _ => None,
                    }),
            };
            if let Some(production_chirho) = default_chirho {
                actions_chirho.retain(|_, action_chirho| {
                    *action_chirho != ActionChirho::ReduceChirho(production_chirho)
                });
            }
            states_chirho.push(StateChirho {
                actions_chirho,
                default_chirho,
                gotos_chirho,
            });
        }
        if !conflicts_chirho.is_empty() {
            let count_chirho = conflicts_chirho.len();
            conflicts_chirho.truncate(12);
            return Err(format!(
                "the grammar has {count_chirho} conflicts\n{}",
                conflicts_chirho.join("\n")
            ));
        }
        Ok(TablesChirho {
            states_chirho,
            starts_chirho: (0..grammar_chirho.starts_chirho.len()).collect(),
        })
    }

    fn conflict_chirho(
        &self,
        state_chirho: usize,
        terminal_chirho: usize,
        shifted_chirho: bool,
        productions_chirho: &[usize],
    ) -> String {
        let mut lines_chirho = vec![format!(
            "in state {state_chirho} before {}:",
            self.grammar_chirho.terminals_chirho[terminal_chirho].name_chirho
        )];
        if shifted_chirho {
            for (production_chirho, dot_chirho) in &self.states_chirho[state_chirho].items_chirho {
                if let Some(production_chirho) = self
                    .grammar_chirho
                    .productions_chirho
                    .get(*production_chirho)
                {
                    lines_chirho.push(format!(
                        "  read {dot_chirho} of {}",
                        self.grammar_chirho
                            .production_text_chirho(production_chirho)
                    ));
                }
            }
        }
        for production_chirho in productions_chirho {
            let production_chirho = &self.grammar_chirho.productions_chirho[*production_chirho];
            lines_chirho.push(format!(
                "  reduce {} ({})",
                self.grammar_chirho
                    .production_text_chirho(production_chirho),
                production_chirho.place_chirho
            ));
        }
        lines_chirho.join("\n")
    }
}

/// Adds to each set the sets its edges lead to, until nothing changes.
fn close_chirho(sets_chirho: &mut [TerminalSetChirho], edges_chirho: &[Vec<usize>]) {
    loop {
        let mut changed_chirho = false;
        for (index_chirho, targets_chirho) in edges_chirho.iter().enumerate().rev() {
            for target_chirho in targets_chirho {
                let more_chirho = sets_chirho[*target_chirho];
                changed_chirho |= sets_chirho[index_chirho].add_all_chirho(&more_chirho);
            }
        }
        if !changed_chirho {
            break;
        }
    }
}

pub fn build_chirho(grammar_chirho: &GrammarChirho) -> Result<TablesChirho, String> {
    let mut builder_chirho = BuilderChirho::new_chirho(grammar_chirho);
    builder_chirho.states_chirho();
    builder_chirho.table_chirho()
}
