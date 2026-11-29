use std::thread::{self, JoinHandle};

#[test]
fn base_test() {
    use std::thread;
    let mut ecs = World::new();

    let mut handelers: Vec<JoinHandle<_>> = Vec::new();

    handelers.push(thread::spawn(|| {
        println!("valami");
    }));

    fn asd(ecs: World) -> World {
        let mut ecs = ecs;
        ecs.spawn_entity(OwnedEntity { teszt: 16 });
        assert!(true);
        ecs
    }
    fn dsa(ecs: &World) {
        assert!(ecs.teszt.component[0] == 16, "az érték nem megfelelő");
    }
    ecs.add_mut_system(asd);
    ecs.add_void_system(dsa);
    ecs = ecs.update();
    ecs.update();
}

Ecs_builder! {
    Components World {
        teszt: u64
    }
}

#[test]
fn ultra_teszt() {
    use std::thread;

    let mut handelers: Vec<JoinHandle<_>> = Vec::new();

    handelers.push(thread::spawn(|| -> usize { 1 }));

    for h in handelers {
        let a = h.join().unwrap();
        println!("szám: {:?}", a);
    }
}
