use crate::opcode_args::ConversionContext;
use num_enum::{IntoPrimitive, TryFromPrimitive};

// 128. ResumeArg: https://docs.python.org/3/library/dis.html#opcode-RESUME
#[derive(TryFromPrimitive, IntoPrimitive, Eq, PartialEq, Copy, Clone, Debug)]
#[repr(u32)]
pub enum ResumeArg {
    FnStart = 0,
    Yield = 1,
    YieldFrom = 2,
    Await = 3,
}

impl<'a> Into<ResumeArg> for ConversionContext<'a> {
    fn into(self: ConversionContext<'a>) -> ResumeArg {
        match self.arg {
            Some(arg) => match arg {
                0 => ResumeArg::FnStart,
                1 => ResumeArg::Yield,
                2 => ResumeArg::YieldFrom,
                3 => ResumeArg::Await,
                _ => panic!("Invalid resume arg"),
            },
            None => panic!("Expected an argument for opcode: Resume"),
        }
    }
}
