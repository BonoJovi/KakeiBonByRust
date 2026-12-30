use serde::{Deserialize, Serialize};
use std::sync::{Mutex, MutexGuard};

/// Locks a mutex, recovering the data if a previous holder panicked.
/// Session state stays usable instead of panicking on a poisoned lock.
fn lock_recover<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[derive(Default, Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct User {
    pub user_id: i64,
    pub name: String,
    pub role: i64,
}

#[derive(Default, Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct SessionInfo {
    pub source_screen: Option<String>,
    pub category1_code: Option<String>,
    pub modal_state: Option<String>,
}

#[derive(Default)]
pub struct SessionState {
    pub current_user: Mutex<Option<User>>,
    pub session_info: Mutex<SessionInfo>,
}

impl SessionState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_user(&self, user: User) {
        *lock_recover(&self.current_user) = Some(user);
    }

    pub fn get_user(&self) -> Option<User> {
        lock_recover(&self.current_user).clone()
    }

    pub fn clear_user(&self) {
        *lock_recover(&self.current_user) = None;
    }

    pub fn is_authenticated(&self) -> bool {
        lock_recover(&self.current_user).is_some()
    }

    pub fn set_source_screen(&self, source_screen: String) {
        lock_recover(&self.session_info).source_screen = Some(source_screen);
    }

    pub fn get_source_screen(&self) -> Option<String> {
        lock_recover(&self.session_info).source_screen.clone()
    }

    pub fn clear_source_screen(&self) {
        lock_recover(&self.session_info).source_screen = None;
    }

    pub fn set_category1_code(&self, category1_code: String) {
        lock_recover(&self.session_info).category1_code = Some(category1_code);
    }

    pub fn get_category1_code(&self) -> Option<String> {
        lock_recover(&self.session_info).category1_code.clone()
    }

    pub fn clear_category1_code(&self) {
        lock_recover(&self.session_info).category1_code = None;
    }

    pub fn set_modal_state(&self, modal_state: String) {
        lock_recover(&self.session_info).modal_state = Some(modal_state);
    }

    pub fn get_modal_state(&self) -> Option<String> {
        lock_recover(&self.session_info).modal_state.clone()
    }

    pub fn clear_modal_state(&self) {
        lock_recover(&self.session_info).modal_state = None;
    }

    pub fn clear_all(&self) {
        self.clear_user();
        *lock_recover(&self.session_info) = SessionInfo::default();
    }
}

#[cfg(test)]
#[path = "unit_tests/session.rs"]
mod tests;
