use java::util::Comparator;

/// Specializes {@link Range} for {@link Number}s.
/// <p>
/// We only offer specializations for Integer, Long, and Double (like Java Streams).
/// </p>
/// @param <N> The Number class.
/// @since 3.13.0
pub struct NumberRange<N: java::lang::Number> {
	base: crate::org::apache::commons::lang3::range::Range,
}

impl<N: java::lang::Number> NumberRange {
	const serialVersionUID: i64 = 1;

	pub fn new(number1: N, number2: N, comp: &java::util::Comparator) -> crate::org::apache::commons::lang3::number_range::NumberRange {
		let mut self_ = NumberRange {
			base: Range::new(number1, number2, comp),
		};
		self_
	}
}

impl<N: java::lang::Number> java::io::Serializable for NumberRange<N> {}