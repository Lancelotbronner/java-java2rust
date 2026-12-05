use crate::com::github::javaparser::ast::node_types::*;
use crate::com::github::javaparser::token_range::TokenRange;
use java::util::Optional;

/// A node that has a Range, which is every Node.
pub trait NodeWithTokenRange<N> {
	fn get_token_range(&self) -> Optional;

	fn set_token_range(&self, range: &TokenRange) -> N;
}