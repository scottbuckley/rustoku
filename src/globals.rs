pub type DigitMask = u16;
pub type CellState = u16;
pub type Digit = u8;
pub type RowCol = u8;

pub const DIGIT1: DigitMask = 0b1;
pub const DIGIT2: DigitMask = 0b10;
pub const DIGIT3: DigitMask = 0b100;
pub const DIGIT4: DigitMask = 0b1000;
pub const DIGIT5: DigitMask = 0b10000;
pub const DIGIT6: DigitMask = 0b100000;
pub const DIGIT7: DigitMask = 0b1000000;
pub const DIGIT8: DigitMask = 0b10000000;
pub const DIGIT9: DigitMask = 0b100000000;
pub const DIGIT_MASK: DigitMask = 0b111111111;