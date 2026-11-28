//! The shared code's reads of the 0.8.0 model, `native_theme::next`, from
//! its `ResolvedTheme`, its serialised form or its `ThemeContext`. What reads
//! no model (the family labels, the pickers' rows, the element list, the
//! Widget Info rows' types) is used from its own module.
//!
//! - [`values`]: a home's value, read by a typed query and from the
//!   serialised form;
//! - [`info`]: a listed element's Widget Info rows;
//! - [`rows`]: a table row's height under the text scale;
//! - [`status`]: the status bar's font and accessibility items;
//! - [`patch`]: the patch that states a colour at a home, which the iced
//!   showcase's route tests and the iced connector's colour-home walk share.

pub mod info;
pub mod patch;
pub mod rows;
pub mod status;
pub mod values;
