use crate::com::github::javaparser::symbolsolver::resolution::naming::*;

/// Each Name can be part either of a Declaration or a Reference to a Declaration.
pub enum NameRole {
	Declaration,
	Reference
}