use std::time::Instant;

#[test]
fn base_test() {
    let mut ecs = A::new();
    let time = Instant::now();

    let a = vec![1, 2, 3, 4];
    let b = a.clone().into_boxed_slice();
    let c = a.into_boxed_slice();

    let s = time.elapsed().as_secs_f64() / 1000f64;
    panic!("millis:{}\nInstant:{:?}", s, time);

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
    ecs = ecs.update();
    ecs.update();
}

Ecs_builder! {
    Components A {
        teszt: u64
    }
}
