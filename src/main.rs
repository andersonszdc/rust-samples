fn main () {
    let rect = (20, 10);

    println!(
        "The area of the rectangle is {} square pixels.",
        area(rect)
    );
}

fn area(dimensions: (i32, i32)) -> i32 {
    dimensions.0 * dimensions.1
}