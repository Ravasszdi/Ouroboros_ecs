pub mod ecs;
pub mod macros;

fn main() {
    let mut ecs = A::new();

    fn asd(_ecs: &A, _delta: &Millisecond, _component: &A) {
        println!("Ez benne van!!!!!");
    }
    ecs.add_void_system(asd);
    ecs.update(&0.0f64);
}

Ecs_builder! {
    A {
        teszt: u64
    }
}
