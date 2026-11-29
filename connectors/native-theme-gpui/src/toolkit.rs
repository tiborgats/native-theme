//! The toolkit side of the connector: the functions that make gpui's and
//! gpui-component's types of the values the crate root's readers take from a
//! resolved theme (the refinements and sizes the [`crate::geometry`]
//! builders return, [`variants`]' button variants, [`base_layer`]'s
//! gpui-base scrollbar styles), and the one variant that reads only the
//! installed gpui-component theme, [`variants::ghost_button`].

pub mod base_layer;
pub(crate) mod geometry;
pub mod variants;
