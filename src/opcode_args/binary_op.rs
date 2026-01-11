use crate::opcode_args::ConversionContext;
use num_enum::{IntoPrimitive, TryFromPrimitive};

#[derive(Debug, Copy, Clone, PartialEq, Eq, TryFromPrimitive, IntoPrimitive)]
#[repr(u8)]
pub enum BinaryOpArg {
    Add = 0,
    And = 1,
    FloorDivide = 2,
    LShift = 3,
    MatrixMultiply = 4,
    Multiply = 5,
    Remainder = 6,
    Or = 7,
    Power = 8,
    RShift = 9,
    Subtract = 10,
    TrueDivide = 11,
    Xor = 12,
    InplaceAdd = 13,
    InplaceAnd = 14,
    InplaceFloorDivide = 15,
    InplaceLShift = 16,
    InplaceMatrixMultiply = 17,
    InplaceMultiply = 18,
    InplaceRemainder = 19,
    InplaceOr = 20,
    InplacePower = 21,
    InplaceRShift = 22,
    InplaceSubtract = 23,
    InplaceTrueDivide = 24,
    InplaceXor = 25,
    Subscript = 26,
}

impl<'a> From<&'a str> for BinaryOpArg {
    fn from(op_str: &'a str) -> Self {
        match op_str {
            "+" => BinaryOpArg::Add,
            "&" => BinaryOpArg::And,
            "//" => BinaryOpArg::FloorDivide,
            "<<" => BinaryOpArg::LShift,
            "@" => BinaryOpArg::MatrixMultiply,
            "*" => BinaryOpArg::Multiply,
            "%" => BinaryOpArg::Remainder,
            "|" => BinaryOpArg::Or,
            "**" => BinaryOpArg::Power,
            ">>" => BinaryOpArg::RShift,
            "-" => BinaryOpArg::Subtract,
            "/" => BinaryOpArg::TrueDivide,
            "^" => BinaryOpArg::Xor,
            "+=" => BinaryOpArg::InplaceAdd,
            "&=" => BinaryOpArg::InplaceAnd,
            "//=" => BinaryOpArg::InplaceFloorDivide,
            "<<=" => BinaryOpArg::InplaceLShift,
            "@=" => BinaryOpArg::InplaceMatrixMultiply,
            "*=" => BinaryOpArg::InplaceMultiply,
            "%=" => BinaryOpArg::InplaceRemainder,
            "|=" => BinaryOpArg::InplaceOr,
            "**=" => BinaryOpArg::InplacePower,
            ">>=" => BinaryOpArg::InplaceRShift,
            "-=" => BinaryOpArg::InplaceSubtract,
            "/=" => BinaryOpArg::InplaceTrueDivide,
            "^=" => BinaryOpArg::InplaceXor,
            "[]" => BinaryOpArg::Subscript,
            _ => panic!("Invalid binary operation"),
        }
    }
}

impl<'a> Into<&'a str> for BinaryOpArg {
    fn into(self) -> &'a str {
        match self {
            BinaryOpArg::Add => "+",
            BinaryOpArg::And => "&",
            BinaryOpArg::FloorDivide => "//",
            BinaryOpArg::LShift => "<<",
            BinaryOpArg::MatrixMultiply => "@",
            BinaryOpArg::Multiply => "*",
            BinaryOpArg::Remainder => "%",
            BinaryOpArg::Or => "|",
            BinaryOpArg::Power => "**",
            BinaryOpArg::RShift => ">>",
            BinaryOpArg::Subtract => "-",
            BinaryOpArg::TrueDivide => "/",
            BinaryOpArg::Xor => "^",
            BinaryOpArg::InplaceAdd => "+=",
            BinaryOpArg::InplaceAnd => "&=",
            BinaryOpArg::InplaceFloorDivide => "//=",
            BinaryOpArg::InplaceLShift => "<<=",
            BinaryOpArg::InplaceMatrixMultiply => "@=",
            BinaryOpArg::InplaceMultiply => "*=",
            BinaryOpArg::InplaceRemainder => "%=",
            BinaryOpArg::InplaceOr => "|=",
            BinaryOpArg::InplacePower => "**=",
            BinaryOpArg::InplaceRShift => ">>=",
            BinaryOpArg::InplaceSubtract => "-=",
            BinaryOpArg::InplaceTrueDivide => "/=",
            BinaryOpArg::InplaceXor => "^=",
            BinaryOpArg::Subscript => "[]",
        }
    }
}

impl<'a> Into<BinaryOpArg> for ConversionContext<'a> {
    fn into(self) -> BinaryOpArg {
        let arg = self.arg.expect("Opcode BinaryOp expected an argument");
        arg.try_into().expect("Invalid binary operation")
    }
}
