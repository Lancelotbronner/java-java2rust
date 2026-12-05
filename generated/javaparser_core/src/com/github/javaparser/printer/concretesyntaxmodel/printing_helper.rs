use crate::com::github::javaparser::printer::concretesyntaxmodel::*;
use java::lang::*;
use crate::com::github::javaparser::printer::stringable::Stringable;

struct PrintingHelper;

impl PrintingHelper {
	fn print_to_string(value: &Object) -> String {
		if java::lang::instance_of::<Stringable>(value) {
			return (value as Stringable).as_string();
		}
		if java::lang::instance_of::<Enum>(value) {
			return (value as Enum).name().toLowerCase();
		} else {
			if value != null {
				return value.toString();
			}
		}
		return "";
	}
}