use crate::java2rust::*;
use java::util::List;
use java::util::Collection;

#[derive(Debug, Hash, Eq, PartialEq)]
pub struct PreanalysisResult {
	crates: List,
	items: List,
}

impl PreanalysisResult {
	pub fn snapshot(crates: &List, items: &Collection) -> PreanalysisResult {
		return PreanalysisResult::new(crates, &List::copyOf(items));
	}
}