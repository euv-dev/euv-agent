use super::*;

/// Behavioral methods for [`DevicePlatform`].
impl DevicePlatform {
    /// Returns `true` when this device represents a mobile or tablet form factor.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for iOS, iPadOS, Android, or HarmonyOS.
    #[must_use]
    pub fn is_mobile(&self) -> bool {
        matches!(
            self,
            Self::Ios | Self::IpadOs | Self::Android | Self::HarmonyOs
        )
    }

    /// Returns the human-readable platform label.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Display platform name.
    #[must_use]
    pub fn display_label(&self) -> &'static str {
        match self {
            Self::MacOs => PLATFORM_LABEL_MACOS,
            Self::Windows => PLATFORM_LABEL_WINDOWS,
            Self::Linux => PLATFORM_LABEL_LINUX,
            Self::Ios => PLATFORM_LABEL_IOS,
            Self::IpadOs => PLATFORM_LABEL_IPADOS,
            Self::Android => PLATFORM_LABEL_ANDROID,
            Self::HarmonyOs => PLATFORM_LABEL_HARMONYOS,
            Self::Web => PLATFORM_LABEL_WEB,
        }
    }
}

/// Accessor helpers for optional fields on [`PeerConnectionConfig`].
impl PeerConnectionConfig {
    /// Returns the connected remote device metadata snapshot if available.
    ///
    /// # Returns
    ///
    /// - `Option<&PeerDeviceInfo>` - Remote device identity reference.
    #[must_use]
    pub fn remote_device_ref(&self) -> Option<&PeerDeviceInfo> {
        let Self { remote_device, .. } = self;
        remote_device.as_ref()
    }
}

/// Accessor helpers for optional fields on [`FileWriteOutcome`].
impl FileWriteOutcome {
    /// Returns the optional pending approval identifier when write requires approval.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Pending approval identifier string.
    #[must_use]
    pub fn pending_approval_id(&self) -> Option<&str> {
        let Self { approval_id, .. } = self;
        approval_id.as_deref()
    }
}

/// Accessor helpers for optional fields on [`CommandExecutionOutcome`].
impl CommandExecutionOutcome {
    /// Returns the optional pending approval identifier when command requires approval.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Pending approval identifier string.
    #[must_use]
    pub fn pending_approval_id(&self) -> Option<&str> {
        let Self { approval_id, .. } = self;
        approval_id.as_deref()
    }
}

/// Recursive lookup helpers for [`FileTreeNode`].
impl FileTreeNode {
    /// Returns `true` when `target` matches a directory node in this tree.
    ///
    /// # Arguments
    ///
    /// - `&str` - Workspace-relative path or root folder name selected by the tree widget.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if `target` refers to a directory entry.
    #[must_use]
    pub fn is_directory_at(&self, target: &str) -> bool {
        let label: &str = if self.get_rel_path().is_empty() {
            self.get_name().as_str()
        } else {
            self.get_rel_path().as_str()
        };
        if label == target {
            return self.get_is_dir();
        }
        self.get_children()
            .iter()
            .any(|child: &Self| child.is_directory_at(target))
    }
}
