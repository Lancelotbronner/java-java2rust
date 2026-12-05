use crate::com::github::javaparser::symbolsolver::reflectionmodel::comparators::*;
use java::lang::*;
use java::util::Comparator;

/// @author Federico Tomassetti
pub struct ClassComparator;

impl ClassComparator {
	pub fn compare(&self, o1: &Class, o2: &Class) -> i32 {
		let mut sub_compare: i32;
		sub_compare = o1.getCanonicalName().compareTo(&o2.getCanonicalName());
		if sub_compare != 0 {
			return sub_compare;
		}
		sub_compare = Boolean::compare(&o1.isAnnotation(), &o2.isAnnotation());
		if sub_compare != 0 {
			return sub_compare;
		}
		sub_compare = Boolean::compare(&o1.isArray(), &o2.isArray());
		if sub_compare != 0 {
			return sub_compare;
		}
		sub_compare = Boolean::compare(&o1.isEnum(), &o2.isEnum());
		if sub_compare != 0 {
			return sub_compare;
		}
		sub_compare = Boolean::compare(&o1.isInterface(), &o2.isInterface());
		if sub_compare != 0 {
			return sub_compare;
		}
		return 0;
	}
}

impl Comparator for ClassComparator {}