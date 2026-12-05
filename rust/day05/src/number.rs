use std::fmt;

#[derive(Clone, Copy, std::hash::Hash, Eq, PartialEq)]
pub struct Number {
    pub value: u32,
}

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}, ", self.value)
    }
}

impl Number {
    pub fn value_to_digits(mut value: u32, base: u32) -> Vec<u8> {
        if value == 0 {
            return vec![0]
        }

        let mut digits = vec![];
        while value > 0 {
            digits.push((value % base) as u8);
            value /= base;
        }

        digits.reverse();
        digits
    }

    pub fn digits_to_value(digits: &Vec<u8>) -> u32 {
        let mut value = 0;

        for digit in digits.iter() {
            value = value * 10 + *digit as u32;
        }

        value
    }

    pub fn len_digits(&self) -> usize {
        if self.value == 0 {
            return 1;
        }

        let mut value = self.value;
        let mut digits = 0;
        while value > 0 { digits += 1; value /= 10; }

        digits
    }

    pub fn append(&self, a: &Number) -> Number {
        let mut new_value = self.value;
        for _ in 0..a.len_digits() {
            new_value *= 10;
        }
        (new_value + a.value).into()
    }

    pub fn multiply(&self, factor: &u32) -> Number {
        (self.value * *factor).into()
    }

    pub fn divide(&self, factor: &u32) -> Number {
        (self.value / *factor).into()
    }

    pub fn replace(&self, a_digits: &Vec<u8>, b_digits: &Vec<u8>) -> Number {
        let mut new_digits = vec![];
        let mut i = 0;

        let self_digits = Self::value_to_digits(self.value, 10);

        while i < self_digits.len() {
            let mut matched = true;
            for j in 0..a_digits.len() {
                if *self_digits.get(i + j).unwrap_or(&10) != a_digits[j] {
                    matched = false;
                    break
                }
            }
            if matched {
                for digit in b_digits.iter() {
                    new_digits.push(digit);
                }
                i += a_digits.len();
            }
            else {
                new_digits.push(&self_digits[i]);
                i += 1;
            }
        }

        new_digits.into()
    }

    pub fn octal(&self) -> Number {
        Self::value_to_digits(self.value, 8).into()
    }

    pub fn backspace(&self) -> Number {
        (self.value / 10).into()
    }
}

impl From<u32> for Number {
    fn from(value: u32) -> Number {
        Number { value }
    }
}

impl From<Vec<u8>> for Number {
    fn from(digits: Vec<u8>) -> Number {
        Number { value: Number::digits_to_value(&digits) }
    }
}

impl From<Vec<&u8>> for Number {
    fn from(digits: Vec<&u8>) -> Number {
        let new_digits = digits.iter().map(|digit| **digit).collect();
        Number { value: Number::digits_to_value(&new_digits) }
    }
}
