use crate::opcode_args::ConversionContext;

// 100-103. PopJumpIf-like instructions:
// - PopJumpIfTrue: https://docs.python.org/3/library/dis.html#opcode-POP_JUMP_IF_TRUE
// - PopJumpIfFalse: https://docs.python.org/3/library/dis.html#opcode-POP_JUMP_IF_FALSE
// - PopJumpIfNotNone: https://docs.python.org/3/library/dis.html#opcode-POP_JUMP_IF_NOT_NONE
// - PopJumpIfNone: https://docs.python.org/3/library/dis.html#opcode-POP_JUMP_IF_NONE

#[derive(Eq, PartialEq, Debug, Copy, Clone)]
pub struct PopJumpArg(pub u8);

impl Into<PopJumpArg> for ConversionContext<'_> {
    fn into(self) -> PopJumpArg {
        let arg = self.arg.expect("Expected argument for opcode") as u8;
        PopJumpArg(arg)
    }
}
