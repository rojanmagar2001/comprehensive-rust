use comprehensive_rust::{
    collatz::collatz_length, fibonacci::fib, nested_array_transpose::transpose,
    references::execute_references, user_defined_types::execute_user_defined_types,
};

fn main() {
    let n = 20;
    println!("fib({n}) = {}", fib(n));
    println!("collatz Length of 11: {}", collatz_length(11));

    let matrix = [[101, 102, 103], [201, 202, 203], [301, 302, 303]];

    println!("Original:");
    for row in matrix {
        println!("{:?}", row);
    }

    let transposed = transpose(matrix);

    println!("\nTransposed:");
    for row in &transposed {
        println!("{:?}", row);
    }

    execute_references();
    execute_user_defined_types();
}
