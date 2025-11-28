pub fn execute_user_defined_types() {
    named_structs();
    tupled_structs();
    enums();
    type_aliases();
    constants();
    statics();
    exercise();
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
    enum Event {
        /// A button was pressed.
        ButtonPressed(Button),

        /// The car has arrived at the given floor.
        CarArrived(Floor),

        /// The car's doors have opened.
        CarDoorOpened,

        /// The car's doors have opened.
        CardDoorClosed,
    }

    /// A floor is represented as an integer.
    type Floor = i32;

    /// A direction of travel.
    #[derive(Debug)]
    enum Direction {
        Up,
        Down,
    }

    /// A user-accessible button.
    #[derive(Debug)]
    enum Button {
        /// A button in the elevator lobby on the given floor.
        LobbyCall(Direction, Floor),

        /// A floor button within the car.
        CarFloor(Floor),
    }

    /// The car has arrived on the given floor
    fn car_arrived(floor: i32) -> Event {
        Event::CarArrived(floor)
    }

    /// The car doors have opened.
    fn car_door_opened() -> Event {
        Event::CarDoorOpened
    }

    /// The card doors have closed.
    fn car_door_closed() -> Event {
        Event::CardDoorClosed
    }

    /// A directional button was pressed in an elevator lobby

    fn execute() {}

    execute();

    let peter = Person::new(String::from("Peter"), 29);
    println!("{}", peter);
}

#[derive(Debug)]
struct Person {
    name: String,
    age: u8,
    sleeping: bool,
}

impl Person {
    pub fn new(name: String, age: u8) -> Self {
        Self {
            name,
            age,
            sleeping: false,
        }
    }
}

impl Person {
    pub fn sleeps(&mut self) {
        self.sleeping = false;
    }
}

impl std::fmt::Display for Person {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Name: {}, Age: {}, Sleeping: {}",
            self.name, self.age, self.sleeping
        )
    }
}
