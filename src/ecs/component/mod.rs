use crate::ecs::{Enumerator, ID, INDEX, Strukt};

/// Ez egy SOA(Struct Of Array) implementáció.
///
pub struct Component {
    id: Vec<ID>,
    literal: Vec<usize>,
    string: Vec<Box<str>>,
    strukt: Vec<Strukt>,
    enumerator: Vec<Enumerator>,
}

impl Component {
    pub fn new() -> Self {
        Self {
            id: Vec::new(),
            literal: Vec::new(),
            string: Vec::new(),
            strukt: Vec::new(),
            enumerator: Vec::new(),
        }
    }

    pub fn spawn(
        &mut self,
        id: ID,
        literal: usize,
        string: Box<str>,
        strukt: Strukt,
        enumerator: Enumerator,
    ) -> Result<(), ()> {
        if self.id.contains(&id) {
            return Err(());
        }
        self.id.push(id);
        self.literal.push(literal);
        self.string.push(string);
        self.strukt.push(strukt);
        Ok(())
    }

    pub fn id_to_index(&self, id: ID) -> Result<INDEX, ()> {
        todo!()
    }
}
