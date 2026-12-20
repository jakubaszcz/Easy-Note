
#[derive(Clone)]
pub struct HotKeys {
    pub hotkeys: u32
}

impl HotKeys {
    pub fn new() -> Self {
        HotKeys { hotkeys: 0 }
    }

    pub fn set(&mut self, hotkeys: u32) {
        self.hotkeys = hotkeys;
    }
}