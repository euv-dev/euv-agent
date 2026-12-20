use super::*;

/// Cross-platform sparse SDR router delegating indexing and `ComputeMode`-configured batch acceleration to [`TextSparseRouter`].
#[derive(Clone, Debug, Getter, GetterMut)]
pub struct SparseIndexRouter {
    /// Underlying deterministic sparse text router.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    pub(crate) inner: TextSparseRouter,
}

/// Bilingual CJK/English command palette matcher backed by [`AliasRouter`].
#[derive(Clone, Debug, Getter, GetterMut)]
pub struct PaletteSparseMatcher {
    /// Underlying alias-expanding sparse router pre-loaded with bilingual palette aliases.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    pub(crate) inner: AliasRouter,
}
