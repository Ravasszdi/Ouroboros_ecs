#[test]
fn base_test() {
    let mut ecs = A::new();

    fn asd(ecs: A) -> A {
        let mut ecs = ecs;
        ecs.spawn_entity(OwnedEntity { teszt: 16 });
        assert!(true);
        ecs
    }
    fn dsa(ecs: &A) {
        assert!(ecs.teszt.component[0] == 16, "az érték nem megfelelő");
    }
    ecs.add_mut_system(asd);
    ecs.add_void_system(dsa);
    ecs.update();
}

Ecs_builder! {
    Components A {
        teszt: u64
    }
}
