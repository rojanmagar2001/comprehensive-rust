pub fn execute_references() {
    shared_reference();
    exclusive_reference();
    slices();
    strings();
    reference_validity();
    execute_geometry();
}

fn shared_reference() {
    let a = 'A';
    let b = 'B';

    let mut r: &char = &a;
    dbg!(r);

    r = &b;
    dbg!(r);
}

fn exclusive_reference() {
    let mut point = (1, 2);
    let x_coord = &mut point.0;

    *x_coord = 20;
    println!("point: {point:?}");
}

fn slices() {
    let a: [i32; 6] = [10, 20, 30, 40, 50, 60];
    println!("a: {a:?}");

    let s: &[i32] = &a[2..4];
    println!("s: {s:?}");
}

fn strings() {
    let s1: &str = "World";
    println!("s1: {s1}");

    let mut s2: String = String::from("Hello ");
    println!("s2: {s2}");

    s2.push_str(s1);
    println!("s2: {s2}");

    let s3: &str = &s2[2..9];
    println!("s3: {s3}");
}

// reference, pointer
// borrowing, ownership
fn reference_validity() {
    // let x: i32;
    // RAII -> Resources Acquisation is initialization
    let x_ref = {
        let x = 10;
        x // shows warning of this variable doesn't live long enough
    };
    dbg!(x_ref);
}

// Calculate the magnitude of a vector by summing the squares of its coordinates
// and taking the square root. User the `sqrt()` method to calculate the square
// root, like `v.sqrt()`
fn magnitude(v: &[f64; 3]) -> f64 {
    let mut mag_squared = 0.0;

    for coord in v {
        mag_squared += coord.powi(2)
    }

    mag_squared.sqrt()
}

// Normalize a vector by calculating its magnitude and dividing all of its
// coordinates by that magnitude.
fn normalize(v: &mut [f64; 3]) {
    let mag = magnitude(v);

    for item in v {
        *item /= mag
    }
}

fn execute_geometry() {
    println!(
        "Magnitude of a unit vector: {}",
        magnitude(&[0.0, 1.0, 0.0])
    );

    let mut v = [1.0, 2.0, 9.0];
    println!("Magnitude of {v:?}: {}", magnitude(&v));

    normalize(&mut v);
    println!("Magnitude of {v:?} after normalization: {} ", magnitude(&v));
}
