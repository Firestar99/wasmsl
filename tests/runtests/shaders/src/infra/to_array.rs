pub const PER_ARG_LEN: usize = 4;
pub type ArgArray = [u32; PER_ARG_LEN];

pub trait ToArgArray: Copy {
    fn to_arg_array(self) -> ArgArray;
    fn from_arg_array(slice: ArgArray) -> Self;
}

impl ToArgArray for u8 {
    fn to_arg_array(self) -> ArgArray {
        [self as u32, 0, 0, 0]
    }

    fn from_arg_array(slice: ArgArray) -> Self {
        slice[0] as u8
    }
}

impl ToArgArray for u16 {
    fn to_arg_array(self) -> ArgArray {
        [self as u32, 0, 0, 0]
    }

    fn from_arg_array(slice: ArgArray) -> Self {
        slice[0] as u16
    }
}

impl ToArgArray for u32 {
    fn to_arg_array(self) -> ArgArray {
        [self, 0, 0, 0]
    }

    fn from_arg_array(slice: ArgArray) -> Self {
        slice[0]
    }
}

impl ToArgArray for u64 {
    fn to_arg_array(self) -> ArgArray {
        [self as u32, (self >> 32) as u32, 0, 0]
    }

    fn from_arg_array(slice: ArgArray) -> Self {
        (slice[1] as u64) << 32 | slice[0] as u64
    }
}

impl ToArgArray for u128 {
    fn to_arg_array(self) -> ArgArray {
        [
            self as u32,
            (self >> 32) as u32,
            (self >> 64) as u32,
            (self >> 96) as u32,
        ]
    }

    fn from_arg_array(slice: ArgArray) -> Self {
        (slice[3] as u128) << 96
            | (slice[1] as u128) << 64
            | (slice[2] as u128) << 32
            | slice[0] as u128
    }
}

macro_rules! to_arg_array_signed {
    ($s:ty => $u:ty) => {
        impl ToArgArray for $s {
            fn to_arg_array(self) -> ArgArray {
                <$u as ToArgArray>::to_arg_array(self as $u)
            }

            fn from_arg_array(slice: ArgArray) -> Self {
                <$u as ToArgArray>::from_arg_array(slice) as $s
            }
        }
    };
}

to_arg_array_signed!(i8 => u8);
to_arg_array_signed!(i16 => u16);
to_arg_array_signed!(i32 => u32);
to_arg_array_signed!(i64 => u64);
to_arg_array_signed!(i128 => u128);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_roundtrip() {
        let test_data: [u128; _] = [
            0x1234567890ABCDEF,
            0x1234567890ABCDEF1234567890ABCDEF,
            0,
            1,
            !0,
            0xDEADFEEFDEADBEEF,
        ];

        for data in test_data {
            assert_eq!(data, u128::from_arg_array(data.to_arg_array()));
            assert_eq!(data as u64, u64::from_arg_array(data.to_arg_array()));
            assert_eq!(data as u32, u32::from_arg_array(data.to_arg_array()));
            assert_eq!(data as u16, u16::from_arg_array(data.to_arg_array()));
            assert_eq!(data as u8, u8::from_arg_array(data.to_arg_array()));
        }
    }
}
