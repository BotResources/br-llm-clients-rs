#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum ToolBanParameter {
    #[default]
    Sent,
    Omitted,
}
