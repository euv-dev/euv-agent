/// Ring-backed random source and private-key loader for explicit rustls [`CryptoProvider`] assembly.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(crate) struct RingCryptoProvider;
