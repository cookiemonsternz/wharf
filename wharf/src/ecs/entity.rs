use gen_id::GenIndex;

#[derive(Clone, Copy, PartialEq, Hash, Debug)]
pub struct Entity {
    pub id: GenIndex<usize, usize>,
}
