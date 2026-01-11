use crate::opcode_args::ConversionContext;

// 112. StoreFast: https://docs.python.org/3/library/dis.html#opcode-STORE_FAST

#[derive(Eq, PartialEq, Debug, Clone, Copy)]
pub struct StoreFastArg<'a> {
    pub index: usize,
    pub name: &'a str,
}

impl<'a> Into<StoreFastArg<'a>> for ConversionContext<'a> {
    fn into(self) -> StoreFastArg<'a> {
        let arg = self.arg.expect("Opcode StoreFast expected an argument");
        let index = arg.try_into().expect("Cannot convert argument to usize");
        let name = self
            .varnames
            .get(index)
            .expect("Invalid index into co_varnames");
        StoreFastArg { index, name }
    }
}
