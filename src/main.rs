#![allow(dead_code, unused_variables)]

// INFO: -----------------------------------------------
// INFO: SUPERTRAITS
// INFO: -----------------------------------------------

struct DrawingInfo {
    line_width: u8,
    color: String,
}

struct Square {
    side: f32,
    info: DrawingInfo,
}

struct Rectangle {
    length: f32,
    width: f32,
    info: DrawingInfo,
}

trait Draw {
    fn draw_object(&self);
}

trait Shape: Draw + OtherTrait + SomeOtherTrait {
    fn area(&self) -> f32;
    fn perimeter(&self) -> f32 {
        println!("Perimeter is not implemented for this shape.");
        0.0
    }
}

trait OtherTrait {}
impl OtherTrait for Square {}
impl OtherTrait for Rectangle {}

trait SomeOtherTrait {}
impl SomeOtherTrait for Square {}
impl SomeOtherTrait for Rectangle {}

impl Shape for Rectangle {
    fn area(&self) -> f32 {
        let area_of_rect = self.length * self.width;
        println!("Rectangle area: {}", area_of_rect);
        area_of_rect
    }

    fn perimeter(&self) -> f32 {
        let perimeter_of_rect = 2.0 * (self.length + self.width);
        println!("Rectangle perimeter: {}", perimeter_of_rect);
        perimeter_of_rect
    }
}

impl Draw for Rectangle {
    fn draw_object(&self) {
        println!(
            "Drawing a rectangle with length: {}, width: {}, line width: {}, color: {}",
            self.length, self.width, self.info.line_width, self.info.color
        );
    }
}

impl Shape for Square {
    fn area(&self) -> f32 {
        let area_of_square = self.side * self.side;
        println!("Square area: {}", area_of_square);
        area_of_square
    }
}

impl Draw for Square {
    fn draw_object(&self) {
        println!(
            "Drawing a square with side: {}, line width: {}, color: {}",
            self.side, self.info.line_width, self.info.color
        );
    }
}

fn shape_properties<T>(shape: T)
where
    T: Shape,
{
    shape.area();
    shape.perimeter();
}

fn main() {}
