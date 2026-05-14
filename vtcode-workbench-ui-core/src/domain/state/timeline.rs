//! Timeline aggregate — ordered sequence of conversation items.
//!
/// The timeline is the main "chat history" of the session.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::super::types::ToolCallId;

/// State of the conversation timeline.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TimelineState {
    /// Ordered list of timeline items (newest at the end).
    pub items: Vec<TimelineItem>,

    /// How many lines from the bottom are scrolled out of view.
    /// 0 = auto-scroll (pinned to bottom).
    pub scroll_offset: usize,

    /// Whether auto-scroll is active (new items appear at bottom).
    pub auto_scroll: bool,
}

/// A single item in the conversation timeline.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TimelineItem {
    /// A message from the user.
    UserMessage {
        text: String,
        timestamp: DateTime<Utc>,
    },

    /// A response from the assistant.
    AssistantMessage {
        id: String,
        content: String,
        streaming: bool,
        timestamp: DateTime<Utc>,
    },

    /// A tool call card embedded in the timeline.
    ToolCall {
        id: ToolCallId,
        tool_name: String,
        status: ToolCallStatus,
    },

    /// A system notification.
    SystemMessage {
        text: String,
        timestamp: DateTime<Utc>,
    },
}

use super::super::types::ToolCallStatus;

impl TimelineState {
    /// Append a user message.
    pub fn push_user_message(&mut self, text: String) {
        self.items.push(TimelineItem::UserMessage {
            text,
            timestamp: Utc::now(),
        });
        if self.auto_scroll {
            self.scroll_offset = 0;
        }
    }

    /// Append or extend the current assistant message.
    /// If the last item is a streaming assistant message, append to it.
    /// Otherwise, start a new one.
    pub fn append_assistant_delta(&mut self, content: &str) {
        if let Some(TimelineItem::AssistantMessage {
            content: existing,
            streaming,
            ..
        }) = self.items.last_mut()
        {
            if *streaming {
                existing.push_str(content);
                return;
            }
        }

        // Start a new assistant message
        self.items.push(TimelineItem::AssistantMessage {
            id: uuid::Uuid::new_v4().to_string(),
            content: content.to_string(),
            streaming: true,
            timestamp: Utc::now(),
        });
        if self.auto_scroll {
            self.scroll_offset = 0;
        }
    }

    /// Mark the current assistant message as complete.
    pub fn finalize_assistant_message(&mut self) {
        if let Some(TimelineItem::AssistantMessage { streaming, .. }) = self.items.last_mut() {
            *streaming = false;
        }
    }

    /// Add a tool call item.
    pub fn push_tool_call(&mut self, id: ToolCallId, tool_name: String) {
        self.items.push(TimelineItem::ToolCall {
            id,
            tool_name,
            status: ToolCallStatus::Pending,
        });
    }

    /// Scroll by delta lines. Positive = scroll down (towards older).
    pub fn scroll(&mut self, delta: i32) {
        if delta > 0 {
            self.scroll_offset = self.scroll_offset.saturating_add(delta as usize);
        } else {
            self.scroll_offset = self.scroll_offset.saturating_sub((-delta) as usize);
        }
        // Disable auto-scroll when user manually scrolls
        self.auto_scroll = false;
    }

    /// Pin to bottom (re-enable auto-scroll).
    pub fn pin_to_bottom(&mut self) {
        self.scroll_offset = 0;
        self.auto_scroll = true;
    }

    /// Number of items in the timeline.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether the timeline is empty.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}
