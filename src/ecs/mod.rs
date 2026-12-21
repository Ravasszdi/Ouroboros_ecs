use crate::ecs::{
    component::{Component, RefComp},
    system::GodSystems,
};

pub mod component;
pub mod system;

/* Temp */

/// TEMP
#[allow(dead_code)]
pub struct Strukt {
    val1: isize,
    val2: f64,
    val3: u128,
}

/// TEMP
#[allow(dead_code)]
pub enum Enumerator {
    Val1,
    Val2(Strukt),
    Val3(ID),
    Val4(INDEX),
    Val5 { val1: usize, val2: i128, val3: i128 },
}

/* Temp End */

pub type ID = usize;
pub type INDEX = usize;

#[allow(dead_code)]
pub enum IdEx {
    ID(ID),
    INDEX(INDEX),
}

#[allow(dead_code)]
pub struct ECS {
    component1: Component,

    systems: Vec<GodSystems>,
    id_counter: ID,
}

impl ECS {
    /// Készít egy új/üres `ECS`-t.
    #[allow(dead_code)]
    pub fn new() -> Self {
        ECS {
            component1: Component::new(),
            systems: Vec::new(),
            id_counter: 0,
        }
    }

    /// Átalakítja az `ECS`-t `RefECS`-é.
    #[allow(dead_code)]
    pub fn into_refecs(&self) -> Result<RefECS<'_>, ()> {
        Ok(RefECS {
            component1: self.component1.into_refcomp()?,
        })
    }

    /// Inkrementálja az `id_counter`-t és vissza hoz egy valid `ID`-t
    #[allow(dead_code)]
    pub fn allocate_id(&mut self) -> ID {
        self.id_counter += 1;
        self.id_counter
    }
}

#[allow(dead_code)]
pub struct RefECS<'a> {
    pub component1: RefComp<'a>,
}
