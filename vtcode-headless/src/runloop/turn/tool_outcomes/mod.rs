//! Tool outcomes module for headless runtime.

pub mod apply;
pub mod dispatch;
pub mod error_handling;
pub mod execution_result;
pub mod handlers_batch;
pub mod helpers;
pub mod response_content;
pub mod subagent_memory;

pub mod dispatch {
    pub mod call;
}
pub mod handlers {
    pub mod budget;
    pub mod fallbacks;
    pub mod guards;
    pub mod looping;
    pub mod rate_limit;
    pub mod recovery;
    pub mod types;
}
