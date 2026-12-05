use std::fmt;

#[derive(Clone)]
pub struct Number {
    pub value: u32,
    digits: Vec<u8>,
}

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{{{}, ", self.value)?;
        for digit in self.digits.iter() { write!(f, "{}", digit)? };
        write!{f, "}}"}
    }
}

impl Number {
    fn value_to_digits(mut value: u32, base: u32) -> Vec<u8> {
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

    fn digits_to_value(digits: &Vec<u8>) -> u32 {
        let mut value = 0;

        for digit in digits.iter() {
            value = value * 10 + *digit as u32;
        }

        value
    }

    pub fn len_digits(&self) -> usize {
        self.digits.len()
    }

    pub fn append(&self, a: &Number) -> Number {
        let mut new_value = self.value;
        for _ in 0..a.digits.len() {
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

    pub fn replace(&self, a: &Number, b: &Number) -> Number {
        let mut new_digits = vec![];
        let mut i = 0;

        while i < self.digits.len() {
            let mut matched = true;
            for j in 0..a.digits.len() {
                if *self.digits.get(i + j).unwrap_or(&10) != a.digits[j] {
                    matched = false;
                    break
                }
            }
            if matched {
                for digit in b.digits.iter() {
                    new_digits.push(digit);
                }
                i += a.digits.len();
            }
            else {
                new_digits.push(&self.digits[i]);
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
        Number { value, digits: Number::value_to_digits(value, 10) }
    }
}

impl From<Vec<u8>> for Number {
    fn from(digits: Vec<u8>) -> Number {
        Number { value: Number::digits_to_value(&digits), digits }
    }
}

impl From<Vec<&u8>> for Number {
    fn from(digits: Vec<&u8>) -> Number {
        let new_digits = digits.iter().map(|digit| **digit).collect();
        Number { value: Number::digits_to_value(&new_digits), digits: new_digits }
    }
}
