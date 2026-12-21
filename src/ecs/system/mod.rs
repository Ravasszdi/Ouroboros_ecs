use crate::ecs::{ECS, RefECS};

/// A `godMutSystem` az egész rendszert tudja változtatni
#[allow(dead_code)]
pub type GodMutSystem = fn(ecs: ECS) -> ECS;

/// A `godVoidSystem` az egész rendszerre van rálátása, de nem tud semmit válltoztatni,
/// a 'godMutSystem'-ek mellet futle
#[allow(dead_code)]
pub type GodVoidSystem = fn(ecs: &ECS);

/// A `mutSystem` egy `Component`-et tud változtatni
#[allow(dead_code)]
pub type MutSystem<C> = fn(comp: &C, ecs: &RefECS) -> C;
#[allow(dead_code)]
pub type VoidSystem = fn(ecs: &RefECS);

/// A `Component` szintű `System`-eknek az enum gyüjteménye
#[allow(dead_code)]
pub enum Systems<C> {
    MutSystem(MutSystem<C>),
    VoidSystem(VoidSystem),
}

/// Az `ECS` szintű `System`-eknek az enum gyüjteménye
#[allow(dead_code)]
pub enum GodSystems {
    GodMutSystem(GodMutSystem),
    GodVoidSystem(GodVoidSystem),
}
