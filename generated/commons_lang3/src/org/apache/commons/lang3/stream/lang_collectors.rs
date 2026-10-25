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
use crate::org::apache::commons::lang3::StringUtils;

/// Implementations of {@link Collector} that implement various reduction operations.
/// <p>
/// This class is called {@code LangCollectors} instead of {@code Collectors} to avoid clashes with {@link Collectors}.
/// </p>
/// @since 3.13.0
pub struct LangCollectors;

impl LangCollectors {
	static CH_NOID: HashSet</* Java */ java::util::stream::Collector::Characteristics /**/> = Collections::emptySet();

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
	pub fn collect<T, R, A>(collector: &/* Java */ java::util::stream::Collector /**/, array: &[T]) -> R {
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
	pub fn joining() -> /* Java */ java::util::stream::Collector /**/ {
		return SimpleCollector::new(StringBuilder::new, StringBuilder::append, StringBuilder::append, StringBuilder::toString, self.CH_NOID);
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
	pub fn joining(delimiter: &/* Java */ java::lang::CharSequence /**/) -> /* Java */ java::util::stream::Collector /**/ {
		return org::apache::commons::lang3::stream::lang_collectors::LangCollectors::joining(delimiter, StringUtils::EMPTY, StringUtils::EMPTY);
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
	pub fn joining(delimiter: &/* Java */ java::lang::CharSequence /**/, prefix: &/* Java */ java::lang::CharSequence /**/, suffix: &/* Java */ java::lang::CharSequence /**/) -> /* Java */ java::util::stream::Collector /**/ {
		return org::apache::commons::lang3::stream::lang_collectors::LangCollectors::joining(delimiter, prefix, suffix, Objects::toString);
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
	pub fn joining(delimiter: &/* Java */ java::lang::CharSequence /**/, prefix: &/* Java */ java::lang::CharSequence /**/, suffix: &/* Java */ java::lang::CharSequence /**/, to_string: &/* Java */ java::util::function::Function /**/) -> /* Java */ java::util::stream::Collector /**/ {
		return SimpleCollector::new(|| StringJoiner::new(delimiter, prefix, suffix), |a, t| a.add(&to_string.apply(t)), StringJoiner::merge, StringJoiner::toString, self.CH_NOID);
	}

	fn new() -> org::apache::commons::lang3::stream::lang_collectors::LangCollectors {// No instance
	}
}

/// Simple implementation class for {@code Collector}.
/// @param <T> the type of elements to be collected
/// @param <R> the type of the result
struct SimpleCollector<T, A, R> {
	accumulator: /* Java */ java::util::function::BiConsumer /**/,
	characteristics: HashSet</* Java */ java::util::stream::Collector::Characteristics /**/>,
	combiner: /* Java */ java::util::function::BinaryOperator /**/,
	finisher: /* Java */ java::util::function::Function /**/,
	supplier: /* Java */ java::util::function::Supplier /**/,
}

impl<T, A, R> SimpleCollector {
	fn new(supplier: &/* Java */ java::util::function::Supplier /**/, accumulator: &/* Java */ java::util::function::BiConsumer /**/, combiner: &/* Java */ java::util::function::BinaryOperator /**/, finisher: &/* Java */ java::util::function::Function /**/, characteristics: HashSet</* Java */ java::util::stream::Collector::Characteristics /**/>) -> org::apache::commons::lang3::stream::lang_collectors::SimpleCollector {
		self.supplier = supplier;
		self.accumulator = accumulator;
		self.combiner = combiner;
		self.finisher = finisher;
		self.characteristics = characteristics;
	}

	pub fn accumulator(&self) -> /* Java */ java::util::function::BiConsumer /**/ {
		return self.accumulator;
	}

	pub fn characteristics(&self) -> HashSet</* Java */ java::util::stream::Collector::Characteristics /**/> {
		return self.characteristics;
	}

	pub fn combiner(&self) -> /* Java */ java::util::function::BinaryOperator /**/ {
		return self.combiner;
	}

	pub fn finisher(&self) -> /* Java */ java::util::function::Function /**/ {
		return self.finisher;
	}

	pub fn supplier(&self) -> /* Java */ java::util::function::Supplier /**/ {
		return self.supplier;
	}
}

impl<T, A, R> /* Java */ java::util::stream::Collector /**/ for SimpleCollector<T, A, R> {}