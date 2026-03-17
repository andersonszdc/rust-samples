struct Rectangle {
    width: i32,
    height: i32
}

fn main () {
    let rect = Rectangle {
        height: 10,
        width: 30
    };

    println!(
        "The area of the rectangle is {} square pixels.",
        area(rect)
    );
}

fn area(rect: Rectangle) -> i32 {
    rect.height * rect.width
}