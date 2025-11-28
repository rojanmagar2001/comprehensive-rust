pub fn execute_user_defined_types() {
    named_structs();
    tupled_structs();
    enums();
    type_aliases();
    constants();
    statics();
}

fn named_structs() {
    struct Person {
        name: String,
        age: u8,
    }

    fn describe(person: &Person) {
        println!("{} is {} years old", person.name, person.age);
    }

    fn execute() {
        let mut peter = Person {
            name: String::from("Peter"),
            age: 27,
        };
        describe(&peter);

        peter.age = 28;
        describe(&peter);

        let name = String::from("Avery");
        let age = 39;
        let avery = Person { name, age };
        describe(&avery);
    }

    execute();
}

fn tupled_structs() {
    struct Point(i32, i32);

    fn execute1() {
        let p = Point(17, 23);
        println!("({}, {})", p.0, p.1);
    }

    // struct PoundsOfForce(f64);
    // struct Newtons(f64);
    //
    // fn compute_thruster_force() -> PoundsOfForce {
    //     PoundsOfForce(300.1)
    // }
    //
    // fn set_thruster_force(_force: Newtons) {}

    fn execute2() {}

    execute1();
    execute2();
}

fn enums() {
    #[derive(Debug)]
    enum Direction {
        Left,
        Right,
    }

    #[derive(Debug)]
    enum PlayerMove {
        Pass,                        // Simple variant
        Run(Direction),              // Tuple variant
        Teleport { x: u32, y: u32 }, // Struct variant
    }

    fn execute() {
        let dir = Direction::Left;
        let player_move: PlayerMove = PlayerMove::Run(dir);
        println!("On this turn: {player_move:?}");
    }

    execute();
}

fn type_aliases() {
    enum CarryableConcreteItem {
        Left,
        Right,
    }

    type Item = CarryableConcreteItem;

    // Aliases are more useful with long, complex types:
    use std::cell::RefCell;
    use std::sync::{Arc, RwLock};
    type PlayerInventory = RwLock<Vec<Arc<RefCell<Item>>>>;
}

fn constants() {
    const DIGEST_SIZE: usize = 3;
    const FILL_VALUE: u8 = calculate_fill_value();

    const fn calculate_fill_value() -> u8 {
        if DIGEST_SIZE < 10 { 42 } else { 13 }
    }

    fn compute_digest(text: &str) -> [u8; DIGEST_SIZE] {
        let mut digest = [FILL_VALUE; DIGEST_SIZE];
        for (idx, &b) in text.as_bytes().iter().enumerate() {
            digest[idx % DIGEST_SIZE] = digest[idx % DIGEST_SIZE].wrapping_add(b);
        }
        digest
    }

    fn execute() {
        let digest = compute_digest("Hello");
        println!("digest: {digest:?}");
    }

    execute();
}

fn statics() {
    // Static variables will live during the whole execution of the program, and therefore will not
    // move:
    static BANNER: &str = "Welcome to RustOS 3.14";

    fn execute() {
        println!("{BANNER}");
    }

    execute();
}

fn exercise() {
    // An event in the elevator system that controller must react to.
    #[derive(Debug)]
    enum Event {}
}
