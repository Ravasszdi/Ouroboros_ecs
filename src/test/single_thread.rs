use crate::test::*;

#[test]
fn base_test() {
    fn init(ecs: World) -> World {
        let mut ecs = ecs;
        ecs.spawn_entity(OwnedEntity {
            teszt: 15,
            teszt2: 10f64,
        });
        assert!(true);
        ecs
    }

    fn teszt_system(ecs: &RawEcs, _delta: &Second, id: ID) -> u64 {
        ecs.teszt[ecs.id_to_index(&id).unwrap()] + 1
    }

    fn teszt_system_verifier(ecs: &RawEcs, _delta: &Second, id: ID) {
        assert!(
            ecs.teszt[ecs.id_to_index(&id).unwrap()] == 16,
            "A system nem jó sorrendben fut le!"
        );
    }

    let mut ecs = World::init_with(init);

    ecs.teszt.add_mut_system(teszt_system);
    ecs.teszt.add_void_system(teszt_system_verifier);

    fn dsa(ecs: &World) {
        assert!(ecs.teszt.component[0] == 15, "az érték nem megfelelő");
    }
    ecs.add_void_system(dsa);
    ecs = ecs.tick();
}
