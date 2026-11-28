#[macro_use]
pub mod component;
#[macro_use]
pub mod system;

#[macro_export]
macro_rules! Ecs_builder {
      {Components $SName:ident {$($name:ident: $type:ty), +}} => {


            type ID =  usize;
            type Index =  usize;


            //ID Index
            #[allow(dead_code)]
            enum IDex {
                ID(ID),
                Index(Index),
            }

            #[allow(dead_code)]
            pub struct $SName{
                  id: Component<ID>,
                  $($name: Component<$type>,)+

                  system: Vec<GodSystemTypes>,
            }

            struct RefEntity<'a>{
                  $(pub $name: &'a $type,)+
            }

            struct OwnedEntity{
                  $(pub $name: $type,)+
            }

            static mut ID_COUNT : ID = 0;

            pub type GodMutSystem = fn(ecs: $SName) -> $SName;
            pub type GodVoidSystem = fn(ecs: &$SName);


            #[allow(dead_code)]
            #[derive(Clone)]
            pub enum GodSystemTypes {
                GodMutSystem(GodMutSystem),
                GodVoidSystem(GodVoidSystem),
            }


            impl $SName {


                #[allow(dead_code)]
                  pub fn new() -> $SName{
                        $SName{
                              id: Component::new(),
                              $($name: Component::new(),)+

                              system: Vec::new(),
                        }
                  }

                  #[allow(dead_code)]
                  fn to_ref_entity(&self, id: usize) -> RefEntity<'_>{
                        RefEntity{
                              $($name: &self.$name.component[id],)+
                        }
                  }

                  #[allow(dead_code)]
                  pub fn add_mut_system(&mut self, system: GodMutSystem) {
                      self.system.push(GodSystemTypes::GodMutSystem(system));
                      self.system.shrink_to_fit();
                  }

                  #[allow(dead_code)]
                  pub fn add_void_system(&mut self, system: GodVoidSystem) {
                      self.system.push(GodSystemTypes::GodVoidSystem(system));
                      self.system.shrink_to_fit();
                  }

                  #[allow(dead_code)]
                  fn destroy_entity(&mut self, idex: IDex) -> Result<(), ()> {
                    let index:Index;
                        match idex {
                              IDex::ID(id)=>{
                                    match self.id.component.binary_search(&id) {
                                          Ok(i)=> index = i,
                                          Err(_) => return Err(()),
                                    }
                              },
                              IDex::Index(i)=>{
                                    if self.id.component.len()<i {
                                          return Err(());
                                    }
                                    index = i;
                              }
                        }

                        self.id.component.swap_remove(index);
                        $(
                        self.$name.component.swap_remove(index);
                        )+
                        Ok(())
                  }

                  #[allow(dead_code)]
                  fn spawn_entity(&mut self, entity: OwnedEntity) -> ID {
                        unsafe{
                        let id = ID_COUNT;
                        ID_COUNT += 1;

                        self.id.component.push(id);
                        $(
                        self.$name.component.push(entity.$name);
                        )+
                        id
                        }
                  }

                  #[allow(dead_code)]
                  fn update(self) -> $SName {
                      let mut ecs = self;
                      let systems = ecs.system.clone();
                      for sys in systems {
                          match sys {
                              GodSystemTypes::GodMutSystem(sys) => {
                                  ecs = sys(ecs);
                              }

                              GodSystemTypes::GodVoidSystem(sys) => {
                                  sys(&ecs);
                              }
                          }
                      }
                      ecs
                  }

                  #[allow(dead_code)]
                  pub fn tick(){}

                  #[allow(dead_code)]
                  pub fn tick_thread(){}

            }

            /*--- System --- */

            System_Builder!($SName);

            /*--- Component ---*/

            Component_Builder!($SName);

    }

}
