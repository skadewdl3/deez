use crate::opcode_args::ConversionContext;

// 56. CompareOp: https://docs.python.org/3/library/dis.html#opcode-COMPARE_OP
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompareOperation {
    LessThan,
    LessThanEqual,
    Equal,
    NotEqual,
    GreaterThan,
    GreaterThanEqual,
}

#[derive(Eq, PartialEq, Debug, Copy, Clone)]
pub struct CompareOpArg {
    pub operation: CompareOperation,
    pub coerce_bool: bool,
}

impl<'a, T> From<T> for CompareOperation
where
    T: AsRef<str>,
{
    fn from(s: T) -> Self {
        match s.as_ref() {
            "<" => CompareOperation::LessThan,
            "<=" => CompareOperation::LessThanEqual,
            "==" => CompareOperation::Equal,
            "!=" => CompareOperation::NotEqual,
            ">" => CompareOperation::GreaterThan,
            ">=" => CompareOperation::GreaterThanEqual,
            _ => panic!("Invalid comparison operation"),
        }
    }
}

impl<'a> Into<&'a str> for CompareOperation {
    fn into(self) -> &'a str {
        match self {
            CompareOperation::LessThan => "<",
            CompareOperation::LessThanEqual => "<=",
            CompareOperation::Equal => "==",
            CompareOperation::NotEqual => "!=",
            CompareOperation::GreaterThan => ">",
            CompareOperation::GreaterThanEqual => ">=",
        }
    }
}

impl<'a> Into<CompareOpArg> for ConversionContext<'a> {
    fn into(self) -> CompareOpArg {
        let arg = self.arg.expect("Expected argument for opcode") as u8;
        let op_index = (arg >> 5) as usize;
        let op_str = self
            .comparisons
            .get(op_index)
            .expect("Invalid index into cmp_op")
            .as_str();
        let coerce_bool = ((arg >> 4) & 1) == 1;
        CompareOpArg {
            operation: op_str.into(),
            coerce_bool,
        }
    }
}
