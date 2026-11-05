use crate::com::github::javaparser::printer::stringable::Stringable;

struct PrintingHelper;

impl PrintingHelper {
	fn print_to_string(value: &java::lang::Object) -> java::lang::String {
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