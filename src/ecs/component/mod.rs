use crate::ecs::{
    Enumerator, ID, INDEX, RefECS, Strukt,
    system::{
        MutSystem,
        Systems::{self},
        VoidSystem,
    },
};

/// Ez egy SOA(Struct Of Array) implementáció.
#[allow(dead_code)]
pub struct Component {
    id: Vec<ID>,
    literal: Vec<usize>,
    string: Vec<Box<[char]>>,
    strukt: Vec<Strukt>,
    enumerator: Vec<Enumerator>,
    func: Vec<fn()>,
    systems: Vec<Systems<Self>>,
}

impl Component {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self {
            id: Vec::new(),
            literal: Vec::new(),
            string: Vec::new(),
            strukt: Vec::new(),
            enumerator: Vec::new(),
            func: Vec::new(),
            systems: Vec::new(),
        }
    }

    /// Készít egy `Record`-ot
    #[allow(dead_code)]
    pub fn spawn(
        &mut self,
        id: ID,
        literal: usize,
        string: Box<[char]>,
        strukt: Strukt,
        enumerator: Enumerator,
        func: fn(),
    ) -> Result<(), ()> {
        if self.id.contains(&id) {
            return Err(());
        }
        self.id.push(id);
        self.literal.push(literal);
        self.string.push(string);
        self.strukt.push(strukt);
        self.enumerator.push(enumerator);
        self.func.push(func);
        Ok(())
    }

    /// Elpusztít egy `Record`-ot
    #[allow(dead_code)]
    pub fn destroy(&mut self, id: ID) {
        let index: usize;
        match self.id_to_index(id) {
            Some(i) => index = i,
            None => return,
        }

        self.id.swap_remove(index);
        self.literal.swap_remove(index);
        self.string.swap_remove(index);
        self.strukt.swap_remove(index);
        self.enumerator.swap_remove(index);
        self.func.swap_remove(index);
    }

    /// megkeresi az adott `id`-nak a `index`-ét, ha nemtalál akkor egy `None`-t ad vissza
    #[allow(dead_code)]
    pub fn id_to_index(&self, id: ID) -> Option<INDEX> {
        let mut i: usize = 0;
        while i < self.id.len() && !(self.id[i] == id) {
            i += 1;
        }
        if i >= self.id.len() {
            return None;
        }
        Some(i)
    }

    #[allow(dead_code)]
    pub fn add_mut_system(&mut self, system: MutSystem<Self>) {
        self.systems.push(Systems::MutSystem(system));
        // futás időben nem bölcs ötlet systemet hozzá adni a rendszerhez vagyis nem probléma
        self.systems.shrink_to_fit();
    }

    #[allow(dead_code)]
    pub fn add_void_system(&mut self, system: VoidSystem) {
        self.systems.push(Systems::VoidSystem(system));
        // futás időben nem bölcs ötlet systemet hozzá adni a rendszerhez vagyis nem probléma
        self.systems.shrink_to_fit();
    }

    /// frissíti a `Component`-eket a `System`-ekkel
    ///
    /// > **!!!HACK!!!**
    #[allow(dead_code)]
    pub fn update(&mut self, ecs: RefECS) {
        if self.systems.len() == 0 {
            return;
        }
        unsafe {
            // HACK --- idéglenes, nem jó ötlet raw pointerekkel szórakozni de addig amedig nem futtatok több systemet párhuzamosan nme kéne hogy probléma legyen
            let systems: *const [Systems<_>] = self.systems.as_slice();
            for system in (*systems).iter() {
                match system {
                    Systems::MutSystem(system) => {
                        system(self, &ecs);
                    }
                    Systems::VoidSystem(system) => {
                        system(&ecs);
                    }
                }
            }
        }
    }

    /// Átalakítja a `Component`-et `RefComp`-á
    #[allow(dead_code)]
    pub fn into_refcomp(&self) -> RefComp<'_> {
        RefComp {
            id: self.id.as_slice(),
            literal: self.literal.as_slice(),
            string: self.string.as_slice(),
            strukt: self.strukt.as_slice(),
            enumerator: self.enumerator.as_slice(),
            func: self.func.as_slice(),
        }
    }
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
pub struct RefComp<'a> {
    pub id: &'a [ID],
    pub literal: &'a [usize],
    pub string: &'a [Box<[char]>],
    pub strukt: &'a [Strukt],
    pub enumerator: &'a [Enumerator],
    pub func: &'a [fn()],
}
