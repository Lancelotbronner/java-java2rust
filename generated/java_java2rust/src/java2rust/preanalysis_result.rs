use java::util::List;
use java::util::Collection;

#[derive(Debug, Hash, Eq, PartialEq)]
pub struct PreanalysisResult {
	crates: java::util::List,
	items: java::util::List,
}

impl PreanalysisResult {
	pub fn snapshot(crates: &java::util::List, items: &java::util::Collection) -> crate::java2rust::preanalysis_result::PreanalysisResult {
		return PreanalysisResult::new(crates, &List::copyOf(items));
	}
}