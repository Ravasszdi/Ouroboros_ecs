#[macro_export]
macro_rules! Component_Builder {
    ($SName:ident) => {
        struct Component<T: Clone> {
            pub component: Vec<T>,

            //Systems in Component are for updateing not for spawning or destroing
            system: Systems<T>,
        }

        impl<T: Clone> Component<T> {
            pub fn new() -> Component<T> {
                Component {
                    component: Vec::new(),
                    system: Systems::new(),
                }
            }

            #[allow(dead_code)]
            pub fn add_mut_system(&mut self, system: MutSystem<T>) {
                self.system.add_mut_system(system)
            }

            #[allow(dead_code)]
            pub fn add_void_system(&mut self, system: VoidSystem<T>) {
                self.system.add_void_system(system)
            }

            #[allow(dead_code)]
            pub fn update(self, ecs: &RawEcs, &delta: &Second) -> Component<T> {
                Component {
                    component: self.system.update(ecs, &delta, self.component),
                    system: self.system,
                }
            }
        }
    };
}
