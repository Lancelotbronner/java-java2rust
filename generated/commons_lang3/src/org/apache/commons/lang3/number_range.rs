use crate::org::apache::commons::lang3::*;
use java::lang::*;
use java::util::Comparator;

/// Specializes {@link Range} for {@link Number}s.
/// <p>
/// We only offer specializations for Integer, Long, and Double (like Java Streams).
/// </p>
/// @param <N> The Number class.
/// @since 3.13.0
pub struct NumberRange<N: Number> {
	base: Range,
}

impl<N: Number> NumberRange {
	const serialVersionUID: i64 = 1;

	pub fn new(number1: N, number2: N, comp: &Comparator) -> NumberRange {
		NumberRange {
			base: Range::new(number1, number2, comp),
		}
	}
}

impl<N: Number> java::io::Serializable for NumberRange<N> {}