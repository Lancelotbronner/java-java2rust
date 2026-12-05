use crate::java2rust::*;
use java::util::List;

#[derive(Debug, Hash, Eq, PartialEq)]
pub struct AnalysisResult {
	functions: List,
}