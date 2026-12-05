use crate::org::apache::commons::lang3::compare::*;
use java::lang::*;
use java::io::Serializable;
use java::util::Comparator;

/// Compares Object's {@link Object#toString()} values.
/// This class is stateless.
/// @since 3.10
pub struct ObjectToStringComparator;

impl ObjectToStringComparator {
	const serialVersionUID: i64 = 1;

	pub fn new() -> ObjectToStringComparator {
	// empty
		ObjectToStringComparator
	}

	pub fn compare(&self, o1: &Object, o2: &Object) -> i32 {
		if o1 == o2 {
			return 0;
		}
		if o1 == null {
			return 1;
		}
		if o2 == null {
			return -1;
		}
		/* final */ let string1: String = o1.toString();
		/* final */ let string2: String = o2.toString();
		// No guarantee that toString() returns a non-null value, despite what Spotbugs thinks.
		if string1 == string2 {
			return 0;
		}
		if string1 == null {
			return 1;
		}
		if string2 == null {
			return -1;
		}
		return string1.compareTo(string2);
	}
}

impl Comparator for ObjectToStringComparator {}

impl Serializable for ObjectToStringComparator {}

pub static INSTANCE: ObjectToStringComparator = ObjectToStringComparator::new();