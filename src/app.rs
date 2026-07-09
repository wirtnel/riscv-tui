

use crate::decoder::{decode, DecodedInst};

#[derive(PartialEq)]
pub enum ActivePane {
    Input,
    History,
}

pub struct App {
    pub input: String,
    pub is_little_endian: bool,
    pub active_pane: ActivePane,
    pub history: Vec<DecodedInst>,
    pub history_idx: usize,
    pub current_preview: Option<DecodedInst>,
}

impl App {
    pub fn new() -> Self {
        Self {
            input: String::new(),
            is_little_endian: true,
            active_pane: ActivePane::Input,
            history: Vec::new(),
            history_idx: 0,
            current_preview: None,
        }
    }

    pub fn update_preview(&mut self) {
        if let Ok(val) = u32::from_str_radix(&self.input, 16) {
            let bytes = val.to_be_bytes();
            let inst = if self.is_little_endian {
                u32::from_le_bytes(bytes)
            } else {
                u32::from_be_bytes(bytes)
            };
            self.current_preview = Some(decode(inst));
        } else {
            self.current_preview = None;
        }
    }

    pub fn commit_to_history(&mut self) {
        if let Some(dec) = self.current_preview.take() {
            self.history.push(dec);
            self.input.clear();
            // Automatically select the newest item
            self.history_idx = self.history.len().saturating_sub(1); 
        }
    }

    pub fn history_up(&mut self) {
        if !self.history.is_empty() && self.history_idx > 0 {
            self.history_idx -= 1;
        }
    }

    pub fn history_down(&mut self) {
        if !self.history.is_empty() && self.history_idx < self.history.len() - 1 {
            self.history_idx += 1;
        }
    }
}
