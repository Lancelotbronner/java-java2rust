use crate::com::github::javaparser::TokenRange;
use java::util::Optional;

/// A node that has a Range, which is every Node.
pub trait NodeWithTokenRange<N> {
	fn get_token_range(&self) -> /* Java */ java::util::Optional /**/;

	fn set_token_range(&self, range: &com::github::javaparser::token_range::TokenRange) -> N;
}