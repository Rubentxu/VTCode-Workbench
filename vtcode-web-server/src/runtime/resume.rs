#[derive(Debug, Clone)]
pub enum ResumeDescriptor {
    ResumeById(String),
    ForkById { id: String, summarize: bool },
}
