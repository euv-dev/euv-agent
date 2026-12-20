use super::*;

/// Default construction for [`SparseIndexRouter`].
impl Default for SparseIndexRouter {
    /// Creates an empty router with compact SDR geometry.
    ///
    /// # Returns
    ///
    /// - `Self` - Newly initialized router with zero entries.
    fn default() -> Self {
        Self::new()
    }
}

/// Thin delegation methods for [`SparseIndexRouter`] over [`TextSparseRouter`].
impl SparseIndexRouter {
    /// Creates an empty [`SparseIndexRouter`] backed by [`TextSparseRouter`] with [`SparseComputeMode::Auto`].
    ///
    /// # Returns
    ///
    /// - `Self` - Newly initialized router with zero entries.
    #[must_use]
    pub fn new() -> Self {
        Self::with_compute_mode(SparseComputeMode::Auto)
    }

    /// Creates an empty [`SparseIndexRouter`] configured with the requested [`SparseComputeMode`].
    ///
    /// # Arguments
    ///
    /// - `SparseComputeMode` - Startup execution mode (`Auto`, `CpuSingle`, `Cpu`, or `Gpu`).
    ///
    /// # Returns
    ///
    /// - `Self` - Newly initialized router using `mode`.
    #[must_use]
    pub fn with_compute_mode(mode: SparseComputeMode) -> Self {
        let config: TextSparseRouterConfig = TextSparseRouterConfig::with_mode(mode);
        let inner: TextSparseRouter = TextSparseRouter::with_config(config).unwrap_or_default();
        Self { inner }
    }

    /// Returns the active [`SparseComputeMode`] configured on this router.
    ///
    /// # Returns
    ///
    /// - `SparseComputeMode` - Configured CPU/GPU execution mode.
    #[must_use]
    pub fn compute_mode(&self) -> SparseComputeMode {
        self.get_inner().get_dispatch_policy().get_compute_mode()
    }

    /// Inserts or replaces the sparse SDR representation associated with `id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Stable external document identifier.
    /// - `&str` - Document text encoded into a sparse distributed representation.
    pub fn upsert(&mut self, id: &str, text: &str) {
        self.get_mut_inner().upsert(id, text);
    }

    /// Removes `id` and its posting-list entries from the router.
    ///
    /// # Arguments
    ///
    /// - `&str` - External document identifier to remove.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `id` existed and was removed.
    pub fn remove(&mut self, id: &str) -> bool {
        self.get_mut_inner().remove(id)
    }

    /// Removes every indexed document and resets internal slot mappings.
    pub fn clear(&mut self) {
        self.get_mut_inner().clear();
    }

    /// Returns the number of indexed external identifiers currently tracked.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of stored documents.
    #[must_use]
    pub fn len(&self) -> usize {
        self.get_inner().len()
    }

    /// Returns `true` when no documents are currently indexed.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `len() == 0`.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.get_inner().is_empty()
    }

    /// Evaluates a single text query against the underlying [`TextSparseRouter`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Natural-language or CJK/English query text.
    /// - `u16` - Inclusive minimum active-bit overlap required (`0` is clamped to `1`).
    /// - `usize` - Maximum number of top-ranked hits to return.
    ///
    /// # Returns
    ///
    /// - `Vec<SparseSearchHit>` - Ranked matches ordered by descending overlap then ascending slot ID.
    #[must_use]
    pub fn query(&self, query_text: &str, min_overlap: u16, top_k: usize) -> Vec<SparseSearchHit> {
        self.get_inner().query(query_text, min_overlap, top_k)
    }

    /// Evaluates a batch of text queries via [`TextSparseRouter::query_batch`] with automatic desktop GPU and cross-platform CPU fallback.
    ///
    /// # Arguments
    ///
    /// - `&[&str]` - Ordered slice of query strings.
    /// - `u16` - Inclusive minimum active-bit overlap required (`0` is clamped to `1`).
    /// - `usize` - Maximum number of top-ranked hits per query.
    ///
    /// # Returns
    ///
    /// - `(Vec<Vec<SparseSearchHit>>, SparseBackendKind)` - Per-query hit lists and the executed backend.
    #[must_use]
    pub fn query_batch(
        &self,
        queries: &[&str],
        min_overlap: u16,
        top_k: usize,
    ) -> (Vec<Vec<SparseSearchHit>>, SparseBackendKind) {
        self.get_inner().query_batch(queries, min_overlap, top_k)
    }
}

/// Default construction for [`PaletteSparseMatcher`].
impl Default for PaletteSparseMatcher {
    /// Creates an empty bilingual palette matcher pre-loaded with [`PALETTE_BILINGUAL_ALIASES`].
    ///
    /// # Returns
    ///
    /// - `Self` - Newly initialized command palette matcher.
    fn default() -> Self {
        Self::new()
    }
}

/// Thin delegation methods for [`PaletteSparseMatcher`] over [`AliasRouter`].
impl PaletteSparseMatcher {
    /// Creates an empty [`PaletteSparseMatcher`] with [`SparseComputeMode::Auto`] pre-loaded with [`PALETTE_BILINGUAL_ALIASES`].
    ///
    /// # Returns
    ///
    /// - `Self` - Newly initialized command palette matcher.
    #[must_use]
    pub fn new() -> Self {
        Self::with_compute_mode(SparseComputeMode::Auto)
    }

    /// Creates an empty [`PaletteSparseMatcher`] configured with `mode` and pre-loaded with [`PALETTE_BILINGUAL_ALIASES`].
    ///
    /// # Arguments
    ///
    /// - `SparseComputeMode` - Startup execution mode (`Auto`, `CpuSingle`, `Cpu`, or `Gpu`).
    ///
    /// # Returns
    ///
    /// - `Self` - Newly initialized command palette matcher using `mode`.
    #[must_use]
    pub fn with_compute_mode(mode: SparseComputeMode) -> Self {
        let config: TextSparseRouterConfig = TextSparseRouterConfig::with_mode(mode);
        let mut inner: AliasRouter = AliasRouter::with_config(config).unwrap_or_default();
        for &(trigger, expansion) in PALETTE_BILINGUAL_ALIASES {
            inner.add_alias(trigger, expansion);
        }
        Self { inner }
    }

    /// Registers or updates a command palette entry with bilingual alias expansion.
    ///
    /// # Arguments
    ///
    /// - `&str` - Stable command identifier.
    /// - `&str` - Visible command label.
    /// - `&str` - Additional searchable keywords or tags.
    pub fn register(&mut self, id: &str, label: &str, keywords: &str) {
        self.get_mut_inner().register(id, label, keywords);
    }

    /// Matches a CJK, English, or mixed palette query against registered commands.
    ///
    /// # Arguments
    ///
    /// - `&str` - User command palette query.
    /// - `usize` - Maximum number of top-ranked command matches to return.
    ///
    /// # Returns
    ///
    /// - `Vec<SparseSearchHit>` - Ranked command hits ordered by relevance.
    #[must_use]
    pub fn match_query(&self, query: &str, top_k: usize) -> Vec<SparseSearchHit> {
        self.get_inner().match_query(query, top_k)
    }

    /// Expands a CJK or English palette query with its paired bilingual command aliases.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw user query or command descriptor.
    ///
    /// # Returns
    ///
    /// - `String` - Trimmed original query augmented with matched bilingual aliases.
    #[must_use]
    pub fn expand_bilingual_query(query: &str) -> String {
        AliasRouter::with_aliases(PALETTE_BILINGUAL_ALIASES).expand_query(query)
    }

    /// Returns the number of registered palette commands.
    ///
    /// # Returns
    ///
    /// - `usize` - Count of indexed command entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.get_inner().len()
    }

    /// Returns `true` when no palette commands are registered.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `len() == 0`.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.get_inner().is_empty()
    }

    /// Removes all registered palette commands while keeping bilingual aliases intact.
    pub fn clear(&mut self) {
        self.get_mut_inner().clear();
    }
}
