pub mod component;
pub mod system;

/* Temp */

/// TEMP
struct Strukt {
    val1: isize,
    val2: f64,
    val3: u128,
}

/// TEMP
enum Enumerator {
    Val1,
    Val2(Strukt),
    Val3(ID),
    Val4(INDEX),
    Val5 { val1: usize, val2: i128, val3: i128 },
}

/* Temp End */

type ID = usize;
type INDEX = usize;

enum IdEx {
    ID(ID),
    INDEX(INDEX),
}

struct ECS {}
