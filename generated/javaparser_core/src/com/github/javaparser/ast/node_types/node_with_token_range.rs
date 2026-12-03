use crate::com::github::javaparser::token_range::TokenRange;
use java::util::Optional;

/// A node that has a Range, which is every Node.
pub trait NodeWithTokenRange<N> {
	fn get_token_range(&self) -> java::util::Optional;

	fn set_token_range(&self, range: &crate::com::github::javaparser::token_range::TokenRange) -> N;
}