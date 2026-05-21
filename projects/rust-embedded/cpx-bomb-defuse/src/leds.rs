#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rgb {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl Rgb {
    pub const BLACK: Self = Self::new(0, 0, 0);
    pub const BLUE: Self = Self::new(0, 0, 32);
    pub const GREEN: Self = Self::new(0, 32, 0);
    pub const ORANGE: Self = Self::new(32, 12, 0);
    pub const PURPLE: Self = Self::new(20, 0, 28);
    pub const RED: Self = Self::new(32, 0, 0);

    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }
}
