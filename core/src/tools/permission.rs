//! Simple tool permission system
//!
//! Following Linus's principle: "Permission system should be 50 lines of code, not 500."

use serde::{Deserialize, Serialize};

/// Simple permission configuration
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct PermissionConfig {
    /// Enable permission checking (default: false for backward compatibility)
    #[serde(default)]
    pub enabled: bool,

    /// Tool whitelist - empty means allow all
    #[serde(default)]
    pub tool_whitelist: Vec<String>,

    /// Tool blacklist - default empty
    #[serde(default)]
    pub tool_blacklist: Vec<String>,

    /// Directory blacklist - default empty
    #[serde(default)]
    pub directory_blacklist: Vec<String>,

    /// Commands requiring confirmation
    #[serde(default)]
    pub dangerous_commands: Vec<String>,
}

/// Simple permission manager
pub struct PermissionManager {
    config: PermissionConfig,
}

impl PermissionManager {
    /// Create new permission manager
    pub fn new(config: PermissionConfig) -> Self {
        Self { config }
    }

    /// Check if tool is allowed
    pub fn is_tool_allowed(&self, tool_name: &str) -> bool {
        if !self.config.enabled {
            return true; // Backward compatibility
        }

        // Check blacklist first
        if self.config.tool_blacklist.contains(&tool_name.to_string()) {
            return false;
        }

        // Check whitelist if not empty
        if !self.config.tool_whitelist.is_empty() {
            return self.config.tool_whitelist.contains(&tool_name.to_string());
        }

        true
    }

    /// Check if path is allowed
    pub fn is_path_allowed(&self, path: &str) -> bool {
        if !self.config.enabled {
            return true;
        }

        self.config.directory_blacklist.iter()
            .all(|blocked| !path.starts_with(blocked))
    }

    /// Check if command needs confirmation
    pub fn needs_confirmation(&self, tool_name: &str, command: &str) -> bool {
        if !self.config.enabled {
            return false;
        }

        self.config.dangerous_commands.iter()
            .any(|dangerous| command.contains(dangerous) || tool_name == "bash")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_permission_manager_disabled() {
        let config = PermissionConfig::default(); // enabled: false
        let manager = PermissionManager::new(config);

        // When disabled, everything should be allowed
        assert!(manager.is_tool_allowed("bash"));
        assert!(manager.is_tool_allowed("rm"));
        assert!(manager.is_path_allowed("/etc/passwd"));
        assert!(!manager.needs_confirmation("bash", "rm -rf /"));
    }

    #[test]
    fn test_permission_manager_whitelist() {
        let config = PermissionConfig {
            enabled: true,
            tool_whitelist: vec!["thinking".to_string(), "task_done".to_string()],
            ..Default::default()
        };
        let manager = PermissionManager::new(config);

        assert!(manager.is_tool_allowed("thinking"));
        assert!(manager.is_tool_allowed("task_done"));
        assert!(!manager.is_tool_allowed("bash"));
        assert!(!manager.is_tool_allowed("unknown"));
    }

    #[test]
    fn test_permission_manager_blacklist() {
        let config = PermissionConfig {
            enabled: true,
            tool_blacklist: vec!["bash".to_string(), "rm".to_string()],
            ..Default::default()
        };
        let manager = PermissionManager::new(config);

        assert!(!manager.is_tool_allowed("bash"));
        assert!(!manager.is_tool_allowed("rm"));
        assert!(manager.is_tool_allowed("thinking"));
        assert!(manager.is_tool_allowed("unknown"));
    }

    #[test]
    fn test_permission_manager_paths() {
        let config = PermissionConfig {
            enabled: true,
            directory_blacklist: vec!["/etc".to_string(), "/root".to_string()],
            ..Default::default()
        };
        let manager = PermissionManager::new(config);

        assert!(!manager.is_path_allowed("/etc/passwd"));
        assert!(!manager.is_path_allowed("/root/secret"));
        assert!(manager.is_path_allowed("/tmp/file"));
        assert!(manager.is_path_allowed("/home/user/file"));
    }

    #[test]
    fn test_permission_manager_dangerous_commands() {
        let config = PermissionConfig {
            enabled: true,
            dangerous_commands: vec!["rm".to_string(), "sudo".to_string()],
            ..Default::default()
        };
        let manager = PermissionManager::new(config);

        assert!(manager.needs_confirmation("bash", "rm file"));
        assert!(manager.needs_confirmation("bash", "sudo ls"));
        assert!(manager.needs_confirmation("bash", "ls")); // bash itself needs confirmation
        assert!(!manager.needs_confirmation("thinking", "some thought"));
    }
}