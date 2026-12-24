use super::*;

#[test]
fn new_ecs_test() {
    fn init(ecs: &mut ECS) {
        let id = ecs.allocate_id();
        _ = ecs.component1.spawn(
            id,
            1,
            Box::new(['A', 'l', 'a', 'd', 'á', 'r']),
            Strukt {
                val1: -42,
                val2: 4.2,
                val3: 1024,
            },
            Enumerator::Val1,
            || println!("Aladár vagyok"),
        );
        let id = ecs.allocate_id();
        _ = ecs.component1.spawn(
            id,
            2,
            Box::new(['B', 'é', 'l', 'a']),
            Strukt {
                val1: 42,
                val2: -4.2,
                val3: 1024 * 2,
            },
            Enumerator::Val1,
            || println!("Béla vagyok"),
        );
        let id = ecs.allocate_id();
        _ = ecs.component1.spawn(
            id,
            3,
            Box::new(['C', 'e', 'c', 'i', 'l']),
            Strukt {
                val1: 64,
                val2: 6.9,
                val3: 1024 * 4,
            },
            Enumerator::Val1,
            || println!("Cecil vagyok"),
        );

        ecs.add_god_void_system(test);
    }
    fn test(ecs: &ECS) {
        let ref_ecs = ecs.into_refecs();
        assert!(
            ref_ecs.component1.id.len() == 3,
            "nem megfelelően lehet hozzá adni Recordokat"
        );
        let mut i: usize = 0;
        while i < 3 {
            assert!(
                ref_ecs.component1.literal[i] == i + 1,
                "nem megfelelő sorrend/adat"
            );
            i += 1;
        }
    }

    let mut ecs = ECS::init_with(init);
    ecs.tick();
}
