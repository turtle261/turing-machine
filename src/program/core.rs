use std::fmt::{Display, Error, Formatter};
use std::mem::replace;

use crate::instruction::{Head, Instruction, Move, State};
use crate::program::Extend;
use crate::{Symbol, With};

/// [`Program`] is a vector-based struct with a limited API for changing
/// and extending but no API for removing and shrinking. The [`Program`]
/// for the Turing machine has a constant size that equals to
/// `(STATES.count() - 1) * (ALPHABET.count())`.
///
/// If you want to extend the program, you can use the [`Extend::extend`] method,
/// but you should be sure that this program can accept all these instructions.
///
/// # Example
/// ```rust
/// extern crate turing_machine;
/// use turing_machine::instruction::{Move, State};
/// use turing_machine::machines::Classic;
/// use turing_machine::program::{Extend, Program};
/// use turing_machine::state::Tape;
/// use turing_machine::TuringMachine;
///
/// fn main() -> Result<(), String> {
///    let alphabet = vec!['t', 'e', 's', 'n', 'i', 'c', 'e', '_'];
///    let mut program = Program::new(alphabet, State(4));
///     program.extend([
///         (1, 't', 2, 'n', Move::Right),
///         (2, 'e', 3, 'i', Move::Right),
///         (3, 's', 4, 'c', Move::Right),
///         (4, 't', 0, 'e', Move::None),
///         // Revers
///         (1, 'n', 2, 't', Move::Right),
///         (2, 'i', 3, 'e', Move::Right),
///         (3, 'c', 4, 's', Move::Right),
///         (4, 'e', 0, 't', Move::None),
///     ])?;
///     let machine = Classic::new(program, '_')?;
///
///     let test = Tape::from("test");
///     let nice = machine.translate_nrm(test.clone())?;
///     println!(
///         "{} {}!",
///         String::from_iter(nice.as_vec()),
///         String::from_iter(test.as_vec())
///     );
///     Ok(())
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program<S: Symbol> {
    container: Vec<Instruction<S>>,
    // Holds indexes into `container` grouped by state id.
    // `state_index[0]` is always empty because state `0` is the halting state.
    state_index: Vec<Vec<usize>>,
    alphabet: Vec<S>,
    l_state: State,
}

impl<S: Symbol> Program<S> {
    #[rustfmt::skip]
    /// Constructs a new [`Program`] with the vector [`Vec<S>`]
    /// and the last state [`State`].
    ///
    /// [`Program`] has a limited size by definition, so it can only hold `(STATES.count() - 1) * (ALPHABET.count())` [`Instruction`]s.
    pub fn new(alphabet: Vec<S>, l_state: State) -> Self {
        let state_index_len = l_state
            .0
            .checked_add(1)
            .expect("new error: state index length overflow");
        let container = Vec::new();
        let state_index = vec![Vec::new(); state_index_len];
        Program { alphabet, container, state_index, l_state }
    }

    /// Returns an [`Vec`] alphabet reference.
    ///
    /// Zero cost method.
    pub fn alphabet(&self) -> &Vec<S> {
        &self.alphabet
    }

    /// Returns [`Ok(Some)`] when [`Head`] is in the program,
    /// [`Ok(None)`] when [`Head`] is not in the program
    /// and [`Err(String)`] when [`Head`] [`State`] is large
    /// then the [`Program`] last state.
    pub fn get(&self, head: &Head<S>) -> Result<Option<&Instruction<S>>, String> {
        if self.l_state < head.state {
            return Err(format!(
                "get error: required state {} is large then largest {}",
                head.state, self.l_state
            ));
        }
        if head.state == State(0) {
            return Ok(None);
        }

        let bucket = &self.state_index[head.state.0];
        for &inst_idx in bucket {
            let inst = &self.container[inst_idx];
            if inst.head.symbol == head.symbol {
                return Ok(Some(inst));
            }
        }

        Ok(None)
    }

    /// Returns [`State`] the program last state.
    pub fn l_state(&self) -> State {
        self.l_state
    }

    #[rustfmt::skip]
    /// Inserts [`Instruction`] in the [`Program`].
    ///
    /// Returns [`Err(String)`] when [`Head`] [`State`] equals to `0`,
    /// [`Head`] or [`Tail`] symbols are not in the [`Program`] alphabet
    /// or the [`Program`] last state is less then [`Head`] or [`crate::instruction::Tail`] states.
    ///
    /// Otherwise returns another [`Ok(Some(Instruction))`] when the [`Head`]
    /// already is in the [`Program`] and set inserting [`Instruction`]
    /// or [`Ok(None)`] when the [`Instruction`] is not in the [`Program`].
    ///
    /// The [`Option`] is very useful in the collision check.
    pub fn insert(&mut self, inst: Instruction<S>) -> Result<Option<Instruction<S>>, String> {
        if inst.head.state == State(0) {
            return Err(format!(
                "set error: instruction {} cannot have 0 state in head",
                inst
            ));
        }
        if !self.alphabet.contains(&inst.head.symbol)
            || !self.alphabet.contains(&inst.tail.symbol) {
            return Err(format!(
                "set error: instruction {} not for program with alphabet {:?}",
                inst, &self.alphabet
            ));
        }
        if self.l_state < inst.head.state || self.l_state < inst.tail.state {
            return Err(format!(
                "set error: instruction {} have states which is large then program largest state {}",
                inst, self.l_state
            ));
        }

        let bucket = &self.state_index[inst.head.state.0];
        let slot = bucket.iter().copied().find(|&inst_idx| {
            self.container[inst_idx].head.symbol == inst.head.symbol
        });
        match slot {
            Some(inst_idx) => Ok(Some(replace(&mut self.container[inst_idx], inst))),
            None => {
                let index = self.container.len();
                self.container.push(inst);
                self.state_index[self.container[index].head.state.0].push(index);
                Ok(None)
            }
        }
    }
}

impl<S: Symbol> With<Program<S>> for Program<S> {
    type Output = Result<Program<S>, String>;

    /// Returns a new [`Program`] by merging this program with another according to these rules:
    /// 1. All [`crate::instruction::Tail`] parts of [`Instruction`]s for this [`Program`]
    ///     will changes their [`State`]s to `self.l_state` if [`crate::instruction::Tail`]
    ///     [`State`] equals to `0`.
    /// 2. All [`Head`] parts of [`Instruction`]s for another [`Program`] will
    ///     increase (or shift) their [`State`]s by `self.l_state`.
    /// 3. All [`crate::instruction::Tail`] parts of [`Instruction`]s
    ///     for another program will also increase (or shift) by `self.l_state`
    ///     but only if [`crate::instruction::Tail`] [`State`] not equals to `0`.
    /// 4. A new [`Program`] `l_state` is set to `self.l_state + other.l_state`.
    fn with(&self, other: &Program<S>) -> Result<Program<S>, String> {
        let checked_add_state = |lhs: State, rhs: State| -> Result<State, String> {
            lhs.0
                .checked_add(rhs.0)
                .map(State)
                .ok_or_else(|| format!("with error: overflow on state add: {} + {}", lhs, rhs))
        };

        if self.alphabet != other.alphabet {
            return Err(format!(
                "extend error: alphabet {:?} and {:?} must be equal",
                &self.alphabet, &other.alphabet
            ));
        }
        let l_state = checked_add_state(self.l_state, other.l_state)?;
        let mut program = Program::new(self.alphabet.clone(), l_state);

        for source in &self.container {
            let mut inst = source.clone();
            if inst.tail.state == State(0) {
                inst.tail.state = checked_add_state(self.l_state, State(1))?;
            }
            program.insert(inst)?;
        }

        for source in &other.container {
            let mut inst = source.clone();
            inst.head.state = checked_add_state(inst.head.state, self.l_state)?;
            inst.tail.state = match inst.tail.state {
                State(0) => State(0),
                state => checked_add_state(state, self.l_state)?,
            };
            program.insert(inst)?;
        }

        Ok(program)
    }
}

impl<S: Symbol, I> Extend<I> for Program<S>
where
    I: IntoIterator<Item = (usize, S, usize, S, Move)>,
{
    /// Extends the [`Program`] by tuples of ([`usize`], [`Symbol`], [`usize`],
    /// [`Symbol`], [`Move`]) the first two elements are going to [`Head`]
    /// and the last three are going to [`crate::instruction::Tail`].
    ///
    /// Returns [`Ok(())`] when the [`Program`] is extended successfully
    /// and the [`Err(String)`] otherwise.
    ///
    /// # Warning
    /// When the [`Instruction`] can be inserted into the [`Program`]
    /// the extending interrupt.
    fn extend(&mut self, iterable: I) -> Result<(), String> {
        for (h_state, h_symbol, t_state, t_symbol, t_movement) in iterable {
            self.insert(Instruction::build(
                State(h_state),
                h_symbol,
                State(t_state),
                t_symbol,
                t_movement,
            ))?;
        }
        Ok(())
    }
}

impl<S: Symbol> Display for Program<S> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        use std::any::type_name;

        write!(
            f,
            "Program<{}> {{ alphabet {:?} instuctions: {}, l_state: {} }}",
            type_name::<S>(),
            self.alphabet,
            self.container.len(),
            self.l_state
        )
    }
}
