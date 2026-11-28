//! The toolkit side of the connector's styles: the colour sources and the
//! functions that make iced's `Style`s of them, which the public
//! [`crate::styles`] functions fill from a resolved theme. Two of its items
//! are public there: [`crate::styles::SegmentPosition`] and
//! [`crate::styles::composite_over`].

#[cfg(feature = "widgets")]
pub(crate) mod styles;
