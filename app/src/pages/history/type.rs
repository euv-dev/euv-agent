use super::*;

/// Resting, hover, and pressed backgrounds paired with invariant border and corner radius for a sidebar thread row.
pub type HistoryRowPaintConfig = (Rc<Cell<Color>>, Color, Rc<Cell<Color>>, Border, f32);

/// Shared pane-level long-press suppression flag, active timer handle, generation counter, and currently held thread slot.
pub type HistoryHoldControl = (
    Rc<Cell<bool>>,
    Rc<Cell<u64>>,
    Rc<Cell<u64>>,
    Rc<RefCell<Option<String>>>,
);
