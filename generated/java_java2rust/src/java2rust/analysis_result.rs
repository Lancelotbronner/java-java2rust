use java::util::List;

#[derive(Debug, Hash, Eq, PartialEq)]
pub struct AnalysisResult {
	preanalysis: crate::java2rust::preanalysis_result::PreanalysisResult,
	functions: java::util::List,
}