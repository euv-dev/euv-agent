use super::*;

/// Outcome returned by refreshing a paired remote PC's sanitized model catalog using HTTP `If-None-Match` ETag revalidation.
#[derive(Clone, Debug, PartialEq)]
pub enum RemoteCatalogFetchOutcome {
    /// Host responded with HTTP `304 Not Modified`; cached catalog remains current.
    NotModified,
    /// Host responded with HTTP `200 OK` carrying a fresh sanitized model catalog snapshot.
    Updated(RemoteModelCatalogResponse),
}
