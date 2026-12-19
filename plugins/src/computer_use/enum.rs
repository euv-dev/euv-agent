use super::*;

/// Native OS accessibility action verb executed via `xa11y` without screen coordinates or screenshots.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ComputerUseActionKind {
    /// Primary activation / invoke (`AXPress` / UIA Invoke / AT-SPI click).
    Press,
    /// Move keyboard focus to the element.
    Focus,
    /// Remove keyboard focus from the element.
    Blur,
    /// Toggle a checkbox, switch, or toggle button.
    Toggle,
    /// Select a list, tab, or menu item.
    Select,
    /// Expand a disclosure, tree node, or combobox.
    Expand,
    /// Collapse an expanded disclosure or tree node.
    Collapse,
    /// Open the element's native context menu.
    ShowMenu,
    /// Increment a numeric slider, stepper, or spin button.
    Increment,
    /// Decrement a numeric slider, stepper, or spin button.
    Decrement,
    /// Scroll the element into its viewport container.
    ScrollIntoView,
    /// Activate / raise an application window or element.
    Activate,
    /// Replace an editable control's text value directly through the accessibility API.
    SetValue,
    /// Type text into an editable control through the accessibility API.
    TypeText,
}

/// High-risk interaction boundary triggering explicit user confirmation prior to execution.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ComputerUseSafetyBoundary {
    /// Target does not cross a guarded confirmation boundary.
    #[default]
    None,
    /// Login, password, OTP, or credential verification control.
    Authentication,
    /// Checkout, billing, purchase, or fund-transfer control.
    Payment,
    /// Destructive delete, send, publish, or final submit control.
    IrreversibleAction,
}

/// Semantic change category emitted when comparing two consecutive compact accessibility snapshots.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ComputerUseDiffKind {
    /// Node appeared in the new snapshot (`+`).
    #[default]
    Added,
    /// Node disappeared from the new snapshot (`-`).
    Removed,
    /// Node retained its stable fingerprint while value or decision states changed (`~`).
    Changed,
}
