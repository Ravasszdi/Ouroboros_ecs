#[macro_use]
pub mod component;
#[macro_use]
pub mod system;

#[macro_export]
macro_rules! Ecs_builder {
      {Components $SName:ident {$($name:ident: $type:ty),+}} => {

            use std::time::Instant;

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


            #[allow(dead_code)]
            #[derive(Clone)]
            struct RawEcs {
                id: Box<[ID]>,

                $($name: Box<[$type]>,)+
            }

            struct RefEntity<'a>{
                  $(pub $name: &'a $type,)+
            }

            struct OwnedEntity{
                  $(pub $name: $type,)+
            }

            static mut ID_COUNT : ID = 0;
            static mut TIME_ANCOR : Option<Instant> = None;
            static mut LAST_TICK : Second = 0.0;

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
                        unsafe{
                            TIME_ANCOR = Some(Instant::now());
                        }


                        $SName{
                              id: Component::new(),
                              $($name: Component::new(),)+

                              system: Vec::new(),
                        }
                  }

                  #[allow(dead_code)]
                  pub fn init_with(init_system: GodMutSystem)-> $SName{
                      let mut ecs = $SName::new();
                      ecs = init_system(ecs);

                      ecs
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

                  //az error innen jön!!
                  #[allow(dead_code)]
                  pub fn tick(self) -> $SName{
                      unsafe{
                          let delta = TIME_ANCOR.unwrap().elapsed().as_secs_f64() - LAST_TICK;
                          LAST_TICK = TIME_ANCOR.unwrap().elapsed().as_secs_f64();

                          let raw_ecs = RawEcs{
                              id: self.id.component.clone().into_boxed_slice(),
                              $($name: self.$name.component.clone().into_boxed_slice(),)+
                          };
                          let mut ecs = self;
                          ecs = ecs.update();

                          let id = ecs.id.update(&raw_ecs, &delta);

                          $(let $name = ecs.$name.update(&raw_ecs, &delta);)+

                          $SName{
                              id: id,
                              $($name: $name,)+
                              system: ecs.system,
                          }
                      }
                  }


                  /*
                  #[allow(dead_code)]
                  pub unsafe fn tick_thread(self)->$SName{
                      unsafe{
                          use std::thread;

                          let delta = TIME_ANCOR.unwrap().elapsed().as_secs_f64() - LAST_TICK;
                          LAST_TICK = TIME_ANCOR.unwrap().elapsed().as_secs_f64();

                          let mut ecs = self;
                          ecs = ecs.update();

                          let raw_ecs = RawEcs{
                              id: ecs.id.component.clone().into_boxed_slice(),
                              $($name: ecs.$name.component.clone().into_boxed_slice(),)+
                          };

                          $(
                          let $name = thread::spawn(move || -> Component<$type> {
                                                        ecs.$name.update(&raw_ecs, &delta)
                                                        });
                          )+

                          $SName{
                              id: ecs.id,
                              $($name: $name.join().unwrap(),)+
                              system: ecs.system,
                          }
                      }
                  }
                  */

                  #[allow(dead_code)]
                  pub fn id_to_index(&self,id:&ID) -> Result<Index, usize>{
                      self.id.component.binary_search(id)
                  }

            }

            impl RawEcs {
                #[allow(dead_code)]
                pub fn id_to_index(&self,id:&ID) -> Result<Index, usize>{
                    self.id.binary_search(id)
                }

            }

            /*--- System --- */

            System_Builder!($SName);

            /*--- Component ---*/

            Component_Builder!($SName);

    }

}
