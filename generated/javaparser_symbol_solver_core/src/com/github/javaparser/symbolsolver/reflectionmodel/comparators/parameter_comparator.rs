use crate::com::github::javaparser::symbolsolver::reflectionmodel::comparators::*;
use java::lang::reflect::Parameter;
use java::util::Comparator;

/// @author Federico Tomassetti
pub struct ParameterComparator;

impl ParameterComparator {
	pub fn compare(&self, o1: &Parameter, o2: &Parameter) -> i32 {
		let compare_name: i32 = o1.getName().compareTo(&o2.getName());
		if compare_name != 0 {
			return compare_name;
		}
		let compare_type: i32 = ClassComparator::new().compare(&o1.getType(), &o2.getType());
		if compare_type != 0 {
			return compare_type;
		}
		return 0;
	}
}

impl Comparator for ParameterComparator {}