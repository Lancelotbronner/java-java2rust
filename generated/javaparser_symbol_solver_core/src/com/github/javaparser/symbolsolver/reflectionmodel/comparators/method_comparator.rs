use crate::com::github::javaparser::symbolsolver::reflectionmodel::comparators::*;
use java::lang::reflect::Method;
use java::util::Comparator;

/// @author Federico Tomassetti
pub struct MethodComparator;

impl MethodComparator {
	pub fn compare(&self, o1: &Method, o2: &Method) -> i32 {
		let compare_name: i32 = o1.getName().compareTo(&o2.getName());
		if compare_name != 0 {
			return compare_name;
		}
		let compare_n_params: i32 = o1.getParameterCount() - o2.getParameterCount();
		if compare_n_params != 0 {
			return compare_n_params;
		}
		for i in 0..o1.getParameterCount() {
			let compare_param: i32 = ParameterComparator::new().compare(o1.getParameters()[i], o2.getParameters()[i]);
			if compare_param != 0 {
				return compare_param;
			}
		}
		let compare_result: i32 = ClassComparator::new().compare(&o1.getReturnType(), &o2.getReturnType());
		if compare_result != 0 {
			return compare_result;
		}
		return 0;
	}
}

impl Comparator for MethodComparator {}