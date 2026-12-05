use crate::org::apache::commons::lang3::stream::*;
use java::lang::*;
use java::util::Arrays;
use java::util::Collections;
use java::util::Objects;
use java::util::Set;
use java::util::StringJoiner;
use java::util::function::BiConsumer;
use java::util::function::BinaryOperator;
use java::util::function::Function;
use java::util::function::Supplier;
use java::util::stream::Collector;
use java::util::stream::Collectors;
use java::util::stream::Stream;
use crate::org::apache::commons::lang3::string_utils::StringUtils;

/// Implementations of {@link Collector} that implement various reduction operations.
/// <p>
/// This class is called {@code LangCollectors} instead of {@code Collectors} to avoid clashes with {@link Collectors}.
/// </p>
/// @since 3.13.0
pub struct LangCollectors;

impl LangCollectors {
	/// Delegates to {@link Stream#collect(Collector)} for a Stream on the given array.
	/// @param <T>       The type of the array elements.
	/// @param <R>       the type of the result.
	/// @param <A>       the intermediate accumulation type of the {@code Collector}.
	/// @param collector the {@code Collector} describing the reduction.
	/// @param array     The array, assumed to be unmodified during use, a null array treated as an empty array.
	/// @return the result of the reduction
	/// @see Stream#collect(Collector)
	/// @see Arrays#stream(Object[])
	/// @see Collectors
	/// @since 3.16.0
	pub fn collect<T, R, A>(collector: &Collector, array: &[T]) -> R {
		return Streams::of(array).collect(collector);
	}

	/// Returns a {@code Collector} that concatenates the input elements, separated by the specified delimiter, in encounter order.
	/// <p>
	/// This is a variation of {@link Collectors#joining()} that works with any element class, not just {@code CharSequence}.
	/// </p>
	/// <p>
	/// For example:
	/// </p>
	/// <pre>
	/// Stream.of(Long.valueOf(1), Long.valueOf(2), Long.valueOf(3))
	/// .collect(LangCollectors.joining())
	/// returns "123"
	/// </pre>
	/// @return A {@code Collector} which concatenates Object elements, separated by the specified delimiter, in encounter order.
	pub fn joining() -> Collector {
		return SimpleCollector::new(StringBuilder::new, StringBuilder::append, StringBuilder::append, StringBuilder::toString, crate::org::apache::commons::lang3::stream::lang_collectors::CH_NOID);
	}

	/// Returns a {@code Collector} that concatenates the input elements, separated by the specified delimiter, in encounter order.
	/// <p>
	/// This is a variation of {@link Collectors#joining(CharSequence)} that works with any element class, not just {@code CharSequence}.
	/// </p>
	/// <p>
	/// For example:
	/// </p>
	/// <pre>
	/// Stream.of(Long.valueOf(1), Long.valueOf(2), Long.valueOf(3))
	/// .collect(LangCollectors.joining("-"))
	/// returns "1-2-3"
	/// </pre>
	/// @param delimiter the delimiter to be used between each element.
	/// @return A {@code Collector} which concatenates Object elements, separated by the specified delimiter, in encounter order.
	pub fn joining(delimiter: &CharSequence) -> Collector {
		return LangCollectors::joining(delimiter, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY, crate::org::apache::commons::lang3::string_utils::StringUtils::EMPTY);
	}

	/// Returns a {@code Collector} that concatenates the input elements, separated by the specified delimiter, with the
	/// specified prefix and suffix, in encounter order.
	/// <p>
	/// This is a variation of {@link Collectors#joining(CharSequence, CharSequence, CharSequence)} that works with any
	/// element class, not just {@code CharSequence}.
	/// </p>
	/// <p>
	/// For example:
	/// </p>
	/// <pre>
	/// Stream.of(Long.valueOf(1), Long.valueOf(2), Long.valueOf(3))
	/// .collect(LangCollectors.joining("-", "[", "]"))
	/// returns "[1-2-3]"
	/// </pre>
	/// @param delimiter the delimiter to be used between each element
	/// @param prefix the sequence of characters to be used at the beginning of the joined result
	/// @param suffix the sequence of characters to be used at the end of the joined result
	/// @return A {@code Collector} which concatenates CharSequence elements, separated by the specified delimiter, in
	/// encounter order
	pub fn joining(delimiter: &CharSequence, prefix: &CharSequence, suffix: &CharSequence) -> Collector {
		return LangCollectors::joining(delimiter, prefix, suffix, Objects::toString);
	}

	/// Returns a {@code Collector} that concatenates the input elements, separated by the specified delimiter, with the specified prefix and suffix, in
	/// encounter order.
	/// <p>
	/// This is a variation of {@link Collectors#joining(CharSequence, CharSequence, CharSequence)} that works with any element class, not just
	/// {@code CharSequence}.
	/// </p>
	/// <p>
	/// For example:
	/// </p>
	/// <pre>{@code
	/// Stream.of(Long.valueOf(1), null, Long.valueOf(3))
	/// .collect(LangCollectors.joining("-", "[", "]", o -> Objects.toString(o, "NUL")))
	/// returns "[1-NUL-3]"
	/// }</pre>
	/// @param delimiter the delimiter to be used between each element
	/// @param prefix    the sequence of characters to be used at the beginning of the joined result
	/// @param suffix    the sequence of characters to be used at the end of the joined result
	/// @param toString  A function that takes an Object and returns a non-null String.
	/// @return A {@code Collector} which concatenates CharSequence elements, separated by the specified delimiter, in encounter order
	pub fn joining(delimiter: &CharSequence, prefix: &CharSequence, suffix: &CharSequence, to_string: &Function) -> Collector {
		return SimpleCollector::new(|| StringJoiner::new(delimiter, prefix, suffix), |a, t| a.add(&to_string.apply(t)), StringJoiner::merge, StringJoiner::toString, crate::org::apache::commons::lang3::stream::lang_collectors::CH_NOID);
	}

	fn new() -> LangCollectors {
	// No instance
		LangCollectors
	}
}

static CH_NOID: Set = Collections::emptySet();

/// Simple implementation class for {@code Collector}.
/// @param <T> the type of elements to be collected
/// @param <R> the type of the result
struct SimpleCollector<T, A, R> {
	accumulator: BiConsumer,
	characteristics: Set,
	combiner: BinaryOperator,
	finisher: Function,
	supplier: Supplier,
}

impl<T, A, R> SimpleCollector {
	fn new(supplier: &Supplier, accumulator: &BiConsumer, combiner: &BinaryOperator, finisher: &Function, characteristics: &Set) -> SimpleCollector {
		let mut self_ = SimpleCollector {
			accumulator: null,
			characteristics: null,
			combiner: null,
			finisher: null,
			supplier: null,
		};

		self_.supplier = supplier;
		self_.accumulator = accumulator;
		self_.combiner = combiner;
		self_.finisher = finisher;
		self_.characteristics = characteristics;
		self_
	}

	pub fn accumulator(&self) -> BiConsumer {
		return self.accumulator;
	}

	pub fn characteristics(&self) -> Set {
		return self.characteristics;
	}

	pub fn combiner(&self) -> BinaryOperator {
		return self.combiner;
	}

	pub fn finisher(&self) -> Function {
		return self.finisher;
	}

	pub fn supplier(&self) -> Supplier {
		return self.supplier;
	}
}

impl<T, A, R> Collector for SimpleCollector<T, A, R> {}