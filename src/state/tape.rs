use std::collections::VecDeque;
use std::fmt::{Display, Error, Formatter};
use std::iter::FromIterator;

use crate::Symbol;

/// [`Tape`] type is the main part of the [`crate::state::Configuration`]
/// and it is based on the [`VecDeque`] type and has similar methods.
///
/// [`Tape`] can be created with the [`Tape::new`] method and [`IntoIterator`]
/// object or with the [`Tape::from`] method as a [`Tape<char>`] but only
/// for [`str`] and [`String`] types.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Tape<S: Symbol> {
    tape: VecDeque<S>,
}

impl<S: Symbol> Tape<S> {
    /// Constructs a new [`Tape`] from [`IntoIterator`] object.
    #[rustfmt::skip]
    pub fn new(symbols: impl IntoIterator<Item = S>) -> Self {
        Tape { tape: VecDeque::from_iter(symbols) }
    }

    /// Returns a [`Vec`] copy of the tape contents.
    pub fn as_vec(&self) -> Vec<S> {
        self.tape.iter().cloned().collect()
    }

    /// Returns an iterator over symbols.
    pub fn iter(&self) -> std::collections::vec_deque::Iter<'_, S> {
        self.tape.iter()
    }

    /// Returns [`Option::Some`] when the index is in the [`Tape`] bounds,
    /// otherwise [`Option::None`].
    pub fn get(&self, index: usize) -> Option<&S> {
        self.tape.get(index)
    }

    /// Inserts the element that implements the [`Symbol`] trait
    /// at the index [`usize`] position. When the index is less
    /// than the length of the [`Tape`], all items are moved to the right.
    ///
    /// # Panics
    /// Panics when the index is large then the [`Tape`] length.
    pub fn insert(&mut self, index: usize, element: S) {
        if index == 0 {
            self.tape.push_front(element);
        } else if index == self.tape.len() {
            self.tape.push_back(element);
        } else {
            self.tape.insert(index, element);
        }
    }

    /// Returns `true` if the [`Tape`] contains symbols, otherwise `false`.
    ///
    /// Note that Turing tape cannot be empty but this method can return `false`
    /// (because the [`Tape`] type is based on the [`Vec`] type).
    pub fn is_empty(&self) -> bool {
        self.tape.is_empty()
    }

    /// Returns the [`Tape`] length. Because symbols cannot be removed
    /// from the [`Tape`] (only replaced), the length of the [`Tape`]
    /// grows indefinitely.
    pub fn len(&self) -> usize {
        self.tape.len()
    }

    /// Sets the [`Symbol`] element at index [`usize`] position.
    ///
    /// # Panics
    /// Panic if the index is out of bounds.
    pub fn set(&mut self, index: usize, element: S) {
        match self.tape.get_mut(index) {
            Some(symbol) => *symbol = element,
            None => panic!(
                "set error: index out of bounds: the len is {} but the index is {}",
                self.tape.len(),
                index
            ),
        }
    }

    pub(crate) fn push_front(&mut self, symbol: S) {
        self.tape.push_front(symbol);
    }

    pub(crate) fn push_back(&mut self, symbol: S) {
        self.tape.push_back(symbol);
    }
}

impl<S: Symbol> Display for Tape<S> {
    #[rustfmt::skip]
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        write!(f, "{}", self.tape.iter()
                                  .map(|s| s.to_string())
                                  .collect::<String>())
    }
}

impl From<&str> for Tape<char> {
    fn from(string: &str) -> Self {
        Tape::new(string.chars())
    }
}

impl From<String> for Tape<char> {
    fn from(string: String) -> Self {
        Tape::new(string.chars())
    }
}
