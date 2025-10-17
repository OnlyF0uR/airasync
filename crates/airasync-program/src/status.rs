#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgramStatus {
    Ok,
    Warning,
    Error,
    Critical,
}
