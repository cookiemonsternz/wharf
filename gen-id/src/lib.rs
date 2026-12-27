use std::{
    default,
    ops::AddAssign,
    sync::{Arc, Mutex},
};

use num::{self, Num, one, zero};

#[derive(Hash, Debug, PartialEq, Eq, Copy, Clone)]
pub struct GenIndex<I: Num + AddAssign + Copy, G: Num + AddAssign + Copy> {
    index: I,
    generation: G,
}

impl<I: Num + AddAssign + Copy, G: Num + AddAssign + Copy> GenIndex<I, G> {
    pub fn get_index(&self) -> I {
        self.index
    }

    pub fn get_generation(&self) -> G {
        self.generation
    }
}

#[derive(Hash, Debug, PartialEq, Clone, Default)]
pub struct GenIndexSet<I: Num + AddAssign + Copy, G: Num + AddAssign + Copy> {
    index_note: I,
    deleted: Vec<GenIndex<I, G>>,
}

impl<I: Num + AddAssign + Copy, G: Num + AddAssign + Copy> GenIndexSet<I, G> {
    pub fn new() -> Arc<Mutex<GenIndexSet<I, G>>> {
        Arc::new(Mutex::new(GenIndexSet {
            deleted: vec![],
            index_note: zero(),
        }))
    }

    pub fn next(&mut self) -> GenIndex<I, G> {
        match self.deleted.pop() {
            Some(mut old_idx) => {
                old_idx.generation += one();
                old_idx
            }
            None => {
                let idx = GenIndex {
                    index: self.index_note,
                    generation: zero(),
                };
                self.index_note += one();
                idx
            }
        }
    }

    pub fn delete_index(&mut self, idx: GenIndex<I, G>) -> Result<(), GenIndexError> {
        if self.deleted.contains(&idx) {
            return Err(GenIndexError::AlreadyDeleted);
        }

        self.deleted.push(idx);

        Ok(())
    }
}

pub enum GenIndexError {
    AlreadyDeleted,
}
