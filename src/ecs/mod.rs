use crate::ecs::{
    component::{Component, RefComp},
    system::{GodMutSystem, GodSystems, GodVoidSystem},
};

pub mod component;
pub mod system;
#[macro_use]
#[cfg(test)]
mod tests;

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
    /// Példányosít egy új/üres `ECS`-t.
    #[allow(dead_code)]
    pub fn new() -> Self {
        ECS {
            component1: Component::new(),
            systems: Vec::new(),
            id_counter: 0,
        }
    }

    /// Példányosít egy új/üres `ECS`-t, és a `system`-el inicializálja.
    #[allow(dead_code)]
    pub fn init_with(system: GodMutSystem) -> Self {
        let mut ecs = Self::new();
        system(&mut ecs);
        ecs
    }

    /// Átalakítja az `ECS`-t `RefECS`-é.
    #[allow(dead_code)]
    pub fn into_refecs(&self) -> RefECS<'_> {
        RefECS {
            component1: self.component1.into_refcomp(),
        }
    }

    /// Inkrementálja az `id_counter`-t és visszahoz új egy valid `ID`-t
    #[allow(dead_code)]
    pub fn allocate_id(&mut self) -> ID {
        // a 0-dik id kimarad de azt leszámítva nincs probléma
        self.id_counter += 1;
        self.id_counter
    }

    /// Hozzáad az `ECS`-hez egy `GodMutSystem`-et
    #[allow(dead_code)]
    pub fn add_god_mut_system(&mut self, system: GodMutSystem) {
        self.systems.push(GodSystems::GodMutSystem(system));
        // futás időben nem bölcs ötlet systemet hozzá adni a rendszerhez vagyis nem probléma
        self.systems.shrink_to_fit();
    }

    /// Hozzáad az `ECS`-hez egy `GodVoidSystem`-et
    #[allow(dead_code)]
    pub fn add_god_void_system(&mut self, system: GodVoidSystem) {
        self.systems.push(GodSystems::GodVoidSystem(system));
        // futás időben nem bölcs ötlet systemet hozzá adni a rendszerhez vagyis nem probléma
        self.systems.shrink_to_fit();
    }

    /// frissíti az `ECS`-t a `GodSystem`-ekkel
    ///
    /// > **!!!HACK!!!**
    #[allow(dead_code)]
    fn update(&mut self) {
        if self.systems.len() == 0 {
            return;
        }

        // HACK --- idéglenes, nem jó ötlet raw pointerekkel szórakozni de addig amedig nem futtatok több systemet párhuzamosan nme kéne hogy probléma legyen
        unsafe {
            let systems: *const [GodSystems] = self.systems.as_slice();
            for system in (*systems).iter() {
                match system {
                    GodSystems::GodMutSystem(system) => {
                        system(self);
                    }
                    GodSystems::GodVoidSystem(system) => {
                        system(&self);
                    }
                }
            }
        }
    }

    /// frissíti az `ECS`-t és a `Component`-eket a hozzárendelt `System`-ekkel
    ///
    /// > **!!!HACK!!!**
    #[allow(dead_code)]
    pub fn tick(&mut self) {
        self.update();
        // HACK --- idéglenes, nem jó ötlet raw pointerekkel szórakozni de addig amedig nem futtatok több systemet párhuzamosan nme kéne hogy probléma legyen
        unsafe {
            let ecs: *mut Self = self;
            let ref_ecs = self.into_refecs();
            (*ecs).component1.update(ref_ecs);
        }
    }
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
pub struct RefECS<'a> {
    pub component1: RefComp<'a>,
}
