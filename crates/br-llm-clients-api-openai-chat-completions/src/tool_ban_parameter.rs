#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum ToolBanParameter {
    Sent,
    Omitted,
}

impl ToolBanParameter {
    pub(crate) fn is_sent(self) -> bool {
        match self {
            ToolBanParameter::Sent => true,
            ToolBanParameter::Omitted => false,
        }
    }
}
