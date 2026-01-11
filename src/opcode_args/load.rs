use crate::opcode_args::ConversionContext;

// 86. LoadFastBorrow: https://docs.python.org/3/library/dis.html#opcode-LOAD_FAST_BORROW
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoadFastBorrowArg<'a> {
    pub index: usize,
    pub name: &'a str,
}

impl<'a> Into<LoadFastBorrowArg<'a>> for ConversionContext<'a> {
    fn into(self) -> LoadFastBorrowArg<'a> {
        let var_index = self.arg.expect("Expected argument for opcode") as usize;
        LoadFastBorrowArg {
            index: var_index,
            name: self
                .varnames
                .get(var_index)
                .expect("Variable name not found")
                .as_str(),
        }
    }
}

// 94. LoadSmallInt: https://docs.python.org/3/library/dis.html#opcode-LOAD_SMALL_INT
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoadSmallIntArg(pub i8);

impl<'a> Into<LoadSmallIntArg> for ConversionContext<'a> {
    fn into(self) -> LoadSmallIntArg {
        let value = self.arg.expect("Expected argument for opcode") as i8;
        LoadSmallIntArg(value)
    }
}
