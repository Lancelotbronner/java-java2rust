use java::util::ArrayList;
use java::util::Collection;
use java::util::Collections;
use java::util::Enumeration;
use java::util::Iterator;
use java::util::List;
use java::util::Objects;
use java::util::Set;
use java::util::Spliterator;
use java::util::Spliterators;
use java::util::Spliterators::AbstractSpliterator;
use java::util::function::BiConsumer;
use java::util::function::BinaryOperator;
use java::util::function::Consumer;
use java::util::function::Function;
use java::util::function::Predicate;
use java::util::function::Supplier;
use java::util::stream::Collector;
use java::util::stream::Collectors;
use java::util::stream::Stream;
use java::util::stream::StreamSupport;
use crate::org::apache::commons::lang3::ArrayUtils;
use crate::org::apache::commons::lang3::function::Failable;
use crate::org::apache::commons::lang3::function::FailableConsumer;
use crate::org::apache::commons::lang3::function::FailableFunction;
use crate::org::apache::commons::lang3::function::FailablePredicate;

/// Provides utility functions, and classes for working with the {@link java.util.stream} package, or more generally, with Java 8 lambdas. More specifically, it
/// attempts to address the fact that lambdas are supposed not to throw Exceptions, at least not checked Exceptions, AKA instances of {@link Exception}. This
/// enforces the use of constructs like:
/// <pre>{@code
/// Consumer<java.lang.reflect.Method> consumer = m -> {
/// try {
/// m.invoke(o, args);
/// } catch (Throwable t) {
/// throw Failable.rethrow(t);
/// }
/// };
/// stream.forEach(consumer);
/// }</pre>
/// <p>
/// Using a {@link FailableStream}, this can be rewritten as follows:
/// </p>
/// <pre>{@code
/// Streams.failable(stream).forEach(m -> m.invoke(o, args));
/// }</pre>
/// <p>
/// Obviously, the second version is much more concise and the spirit of Lambda expressions is met better than in the first version.
/// </p>
/// @see Stream
/// @see Failable
/// @since 3.11
pub struct Streams;

impl Streams {
	/// Converts the given {@link Collection} into a {@link FailableStream}. This is basically a simplified, reduced version
	/// of the {@link Stream} class, with the same underlying element stream, except that failable objects, like
	/// {@link FailablePredicate}, {@link FailableFunction}, or {@link FailableConsumer} may be applied, instead of
	/// {@link Predicate}, {@link Function}, or {@link Consumer}. The idea is to rewrite a code snippet like this:
	/// <pre>
	/// {@code
	/// final List<O> list;
	/// final Method m;
	/// final Function<O, String> mapper = (o) -> {
	/// try {
	/// return (String) m.invoke(o);
	/// } catch (Throwable t) {
	/// throw Failable.rethrow(t);
	/// }
	/// };
	/// final List<String> strList = list.stream().map(mapper).collect(Collectors.toList());
	/// }
	/// </pre>
	/// as follows:
	/// <pre>
	/// {@code
	/// final List<O> list;
	/// final Method m;
	/// final List<String> strList = Failable.stream(list.stream()).map((o) -> (String) m.invoke(o)).collect(Collectors.toList());
	/// }
	/// </pre>
	/// While the second version may not be <em>quite</em> as efficient (because it depends on the creation of additional,
	/// intermediate objects, of type FailableStream), it is much more concise, and readable, and meets the spirit of Lambdas
	/// better than the first version.
	/// @param <T> The streams element type.
	/// @param stream The stream, which is being converted.
	/// @return The {@link FailableStream}, which has been created by converting the stream.
	/// @since 3.13.0
	pub fn failable_stream<T>(stream: &/* Java */ java::util::Collection /**/) -> org::apache::commons::lang3::stream::streams::FailableStream {
		return org::apache::commons::lang3::stream::streams::Streams::failable_stream(&org::apache::commons::lang3::stream::streams::Streams::of(stream));
	}

	/// Converts the given {@link Stream stream} into a {@link FailableStream}. This is basically a simplified, reduced
	/// version of the {@link Stream} class, with the same underlying element stream, except that failable objects, like
	/// {@link FailablePredicate}, {@link FailableFunction}, or {@link FailableConsumer} may be applied, instead of
	/// {@link Predicate}, {@link Function}, or {@link Consumer}. The idea is to rewrite a code snippet like this:
	/// <pre>
	/// {@code
	/// final List<O> list;
	/// final Method m;
	/// final Function<O, String> mapper = (o) -> {
	/// try {
	/// return (String) m.invoke(o);
	/// } catch (Throwable t) {
	/// throw Failable.rethrow(t);
	/// }
	/// };
	/// final List<String> strList = list.stream().map(mapper).collect(Collectors.toList());
	/// }
	/// </pre>
	/// as follows:
	/// <pre>
	/// {@code
	/// final List<O> list;
	/// final Method m;
	/// final List<String> strList = Failable.stream(list.stream()).map((o) -> (String) m.invoke(o)).collect(Collectors.toList());
	/// }
	/// </pre>
	/// While the second version may not be <em>quite</em> as efficient (because it depends on the creation of additional,
	/// intermediate objects, of type FailableStream), it is much more concise, and readable, and meets the spirit of Lambdas
	/// better than the first version.
	/// @param <T> The streams element type.
	/// @param stream The stream, which is being converted.
	/// @return The {@link FailableStream}, which has been created by converting the stream.
	/// @since 3.13.0
	pub fn failable_stream<T>(stream: &/* Java */ java::util::stream::Stream /**/) -> org::apache::commons::lang3::stream::streams::FailableStream {
		return FailableStream::new(stream);
	}

	/// Shorthand for {@code Streams.failableStream(value == null ? Stream.empty() : Stream.of(value))}.
	/// @param <T> the type of stream elements.
	/// @param value the single element of the new stream, may be {@code null}.
	/// @return the new FailableStream on {@code value} or an empty stream.
	/// @since 3.15.0
	pub fn failable_stream<T>(value: T) -> org::apache::commons::lang3::stream::streams::FailableStream {
		return org::apache::commons::lang3::stream::streams::Streams::failable_stream(&org::apache::commons::lang3::stream::streams::Streams::stream_of(value));
	}

	/// Shorthand for {@code Streams.failableStream(Streams.of(arrayValues))}.
	/// @param <T> the type of stream elements.
	/// @param values the elements of the new stream, may be {@code null}.
	/// @return the new FailableStream on {@code values} or an empty stream.
	/// @since 3.14.0
	pub fn failable_stream<T>(values: &[T]) -> org::apache::commons::lang3::stream::streams::FailableStream {
		return org::apache::commons::lang3::stream::streams::Streams::failable_stream(&org::apache::commons::lang3::stream::streams::Streams::of(values));
	}

	/// Streams only instances of the give Class in a collection.
	/// <p>
	/// This method shorthand for:
	/// </p>
	/// <pre>
	/// {@code (Stream<E>) Streams.toStream(collection).filter(collection, SomeClass.class::isInstance);}
	/// </pre>
	/// @param <E> the type of elements in the collection we want to stream.
	/// @param clazz the type of elements in the collection we want to stream.
	/// @param collection the collection to stream or null.
	/// @return A non-null stream that only provides instances we want.
	/// @since 3.13.0
	pub fn instances_of<E>(clazz: &/* Java */ java::lang::Class /**/, collection: &/* Java */ java::util::Collection /**/) -> /* Java */ java::util::stream::Stream /**/ {
		return org::apache::commons::lang3::stream::streams::Streams::instances_of(clazz, &org::apache::commons::lang3::stream::streams::Streams::of(collection));
	}

	fn instances_of<E>(clazz: &/* Java */ java::lang::Class /**/, stream: &/* Java */ java::util::stream::Stream /**/) -> /* Java */ java::util::stream::Stream /**/ {
		return org::apache::commons::lang3::stream::streams::Streams::of(stream).filter(clazz::isInstance) as Stream<E>;
	}

	/// Streams the non-null elements of a collection.
	/// @param <E> the type of elements in the collection.
	/// @param collection the collection to stream or null.
	/// @return A non-null stream that filters out null elements.
	/// @since 3.13.0
	pub fn non_null<E>(collection: &/* Java */ java::util::Collection /**/) -> /* Java */ java::util::stream::Stream /**/ {
		return org::apache::commons::lang3::stream::streams::Streams::of(collection).filter(Objects::nonNull);
	}

	/// Streams the non-null element.
	/// @param <E> the type of elements in the collection.
	/// @param array the element to stream or null.
	/// @return A non-null stream that filters out a null element.
	/// @since 3.15.0
	pub fn non_null<E>(array: E) -> /* Java */ java::util::stream::Stream /**/ {
		return org::apache::commons::lang3::stream::streams::Streams::non_null(&org::apache::commons::lang3::stream::streams::Streams::stream_of(array));
	}

	/// Streams the non-null elements of an array.
	/// @param <E> the type of elements in the collection.
	/// @param array the array to stream or null.
	/// @return A non-null stream that filters out null elements.
	/// @since 3.13.0
	pub fn non_null<E>(array: &[E]) -> /* Java */ java::util::stream::Stream /**/ {
		return org::apache::commons::lang3::stream::streams::Streams::non_null(&org::apache::commons::lang3::stream::streams::Streams::of(array));
	}

	/// Streams the non-null elements of a stream.
	/// @param <E> the type of elements in the collection.
	/// @param stream the stream to stream or null.
	/// @return A non-null stream that filters out null elements.
	/// @since 3.13.0
	pub fn non_null<E>(stream: &/* Java */ java::util::stream::Stream /**/) -> /* Java */ java::util::stream::Stream /**/ {
		return org::apache::commons::lang3::stream::streams::Streams::of(stream).filter(Objects::nonNull);
	}

	/// Delegates to {@link Collection#stream()} or returns {@link Stream#empty()} if the collection is null.
	/// @param <E> the type of elements in the collection.
	/// @param collection the collection to stream or null.
	/// @return {@link Collection#stream()} or {@link Stream#empty()} if the collection is null.
	/// @since 3.13.0
	pub fn of<E>(collection: &/* Java */ java::util::Collection /**/) -> /* Java */ java::util::stream::Stream /**/ {
		return if collection == null { Stream::empty() } else { collection.stream() };
	}

	/// Streams the elements of the given enumeration in order.
	/// @param <E> The enumeration element type.
	/// @param enumeration The enumeration to stream.
	/// @return a new stream.
	/// @since 3.13.0
	pub fn of<E>(enumeration: &/* Java */ java::util::Enumeration /**/) -> /* Java */ java::util::stream::Stream /**/ {
		return StreamSupport::stream(EnumerationSpliterator::new(Long::MAX_VALUE, Spliterator::ORDERED, enumeration), false);
	}

	/// Creates a sequential stream on the given Iterable.
	/// @param <E> the type of elements in the Iterable.
	/// @param iterable the Iterable to stream or null.
	/// @return a new Stream or {@link Stream#empty()} if the Iterable is null.
	/// @since 3.13.0
	pub fn of<E>(iterable: &/* Java */ java::lang::Iterable /**/) -> /* Java */ java::util::stream::Stream /**/ {
		return if iterable == null { Stream::empty() } else { StreamSupport::stream(&iterable.spliterator(), false) };
	}

	/// Creates a sequential stream on the given Iterator.
	/// @param <E> the type of elements in the Iterator.
	/// @param iterator the Iterator to stream or null.
	/// @return a new Stream or {@link Stream#empty()} if the Iterator is null.
	/// @since 3.13.0
	pub fn of<E>(iterator: &/* Java */ java::util::Iterator /**/) -> /* Java */ java::util::stream::Stream /**/ {
		return if iterator == null { Stream::empty() } else { StreamSupport::stream(&Spliterators::spliteratorUnknownSize(iterator, Spliterator::ORDERED), false) };
	}

	/// Returns the stream or {@link Stream#empty()} if the stream is null.
	/// @param <E> the type of elements in the collection.
	/// @param stream the stream to stream or null.
	/// @return the stream or {@link Stream#empty()} if the stream is null.
	/// @since 3.13.0
	fn of<E>(stream: &/* Java */ java::util::stream::Stream /**/) -> /* Java */ java::util::stream::Stream /**/ {
		return if stream == null { Stream::empty() } else { stream };
	}

	/// Null-safe version of {@link Stream#of(Object[])}.
	/// @param <T> the type of stream elements.
	/// @param values the elements of the new stream, may be {@code null}.
	/// @return the new stream on {@code values} or {@link Stream#empty()}.
	/// @since 3.13.0
	pub fn of<T>(values: &[T]) -> /* Java */ java::util::stream::Stream /**/ {
		return if values == null { Stream::empty() } else { Stream::of(values) };
	}

	/// Converts the given {@link Collection} into a {@link FailableStream}. This is basically a simplified, reduced version
	/// of the {@link Stream} class, with the same underlying element stream, except that failable objects, like
	/// {@link FailablePredicate}, {@link FailableFunction}, or {@link FailableConsumer} may be applied, instead of
	/// {@link Predicate}, {@link Function}, or {@link Consumer}. The idea is to rewrite a code snippet like this:
	/// <pre>
	/// {@code
	/// final List<O> list;
	/// final Method m;
	/// final Function<O, String> mapper = (o) -> {
	/// try {
	/// return (String) m.invoke(o);
	/// } catch (Throwable t) {
	/// throw Failable.rethrow(t);
	/// }
	/// };
	/// final List<String> strList = list.stream().map(mapper).collect(Collectors.toList());
	/// }
	/// </pre>
	/// as follows:
	/// <pre>
	/// {@code
	/// final List<O> list;
	/// final Method m;
	/// final List<String> strList = Failable.stream(list.stream()).map((o) -> (String) m.invoke(o)).collect(Collectors.toList());
	/// }
	/// </pre>
	/// While the second version may not be <em>quite</em> as efficient (because it depends on the creation of additional,
	/// intermediate objects, of type FailableStream), it is much more concise, and readable, and meets the spirit of Lambdas
	/// better than the first version.
	/// @param <E> The streams element type.
	/// @param collection The stream, which is being converted.
	/// @return The {@link FailableStream}, which has been created by converting the stream.
	/// @deprecated Use {@link #failableStream(Collection)}.
	pub fn stream<E>(collection: &/* Java */ java::util::Collection /**/) -> org::apache::commons::lang3::stream::streams::FailableStream {
		return org::apache::commons::lang3::stream::streams::Streams::failable_stream(collection);
	}

	/// Converts the given {@link Stream stream} into a {@link FailableStream}. This is basically a simplified, reduced
	/// version of the {@link Stream} class, with the same underlying element stream, except that failable objects, like
	/// {@link FailablePredicate}, {@link FailableFunction}, or {@link FailableConsumer} may be applied, instead of
	/// {@link Predicate}, {@link Function}, or {@link Consumer}. The idea is to rewrite a code snippet like this:
	/// <pre>
	/// {@code
	/// final List<O> list;
	/// final Method m;
	/// final Function<O, String> mapper = (o) -> {
	/// try {
	/// return (String) m.invoke(o);
	/// } catch (Throwable t) {
	/// throw Failable.rethrow(t);
	/// }
	/// };
	/// final List<String> strList = list.stream().map(mapper).collect(Collectors.toList());
	/// }
	/// </pre>
	/// as follows:
	/// <pre>
	/// {@code
	/// final List<O> list;
	/// final Method m;
	/// final List<String> strList = Failable.stream(list.stream()).map((o) -> (String) m.invoke(o)).collect(Collectors.toList());
	/// }
	/// </pre>
	/// While the second version may not be <em>quite</em> as efficient (because it depends on the creation of additional,
	/// intermediate objects, of type FailableStream), it is much more concise, and readable, and meets the spirit of Lambdas
	/// better than the first version.
	/// @param <T> The streams element type.
	/// @param stream The stream, which is being converted.
	/// @return The {@link FailableStream}, which has been created by converting the stream.
	/// @deprecated Use {@link #failableStream(Stream)}.
	pub fn stream<T>(stream: &/* Java */ java::util::stream::Stream /**/) -> org::apache::commons::lang3::stream::streams::FailableStream {
		return org::apache::commons::lang3::stream::streams::Streams::failable_stream(stream);
	}

	fn stream_of<T>(value: T) -> /* Java */ java::util::stream::Stream /**/ {
		return if value == null { Stream::empty() } else { Stream::of(value) };
	}

	/// Returns a {@link Collector} that accumulates the input elements into a new array.
	/// @param <T> the type of the input elements
	/// @param elementType Type of an element in the array.
	/// @return a {@link Collector} which collects all the input elements into an array, in encounter order
	pub fn to_array<T>(element_type: &/* Java */ java::lang::Class /**/) -> /* Java */ java::util::stream::Collector /**/ {
		return ArrayCollector::new(element_type);
	}

	pub fn new() -> org::apache::commons::lang3::stream::streams::Streams {// empty
	}
}

/// A Collector type for arrays.
/// @param <E> The array type.
pub struct ArrayCollector<E> {
	element_type: /* Java */ java::lang::Class /**/,
}

impl<E> ArrayCollector {
	static characteristics: HashSet</* Java */ java::util::stream::Collector::Characteristics /**/> = Collections::emptySet();

	pub fn new(element_type: &/* Java */ java::lang::Class /**/) -> org::apache::commons::lang3::stream::streams::ArrayCollector {
		self.elementType = Objects::requireNonNull(element_type, "elementType");
	}

	pub fn accumulator(&self) -> /* Java */ java::util::function::BiConsumer /**/ {
		return Vec::add;
	}

	pub fn characteristics(&self) -> HashSet</* Java */ java::util::stream::Collector::Characteristics /**/> {
		return self.characteristics;
	}

	pub fn combiner(&self) -> /* Java */ java::util::function::BinaryOperator /**/ {
		return |left, right| {
			left.add_all(right);
			return left;
		};
	}

	pub fn finisher(&self) -> /* Java */ java::util::function::Function /**/ {
		return |list| list.toArray(&ArrayUtils::new_instance(self.element_type, &list.size()));
	}

	pub fn supplier(&self) -> /* Java */ java::util::function::Supplier /**/ {
		return ArrayList::new;
	}
}

impl<E> /* Java */ java::util::stream::Collector /**/ for ArrayCollector<E> {}

/// Helps implement {@link Streams#of(Enumeration)}.
/// @param <T> The element type.
struct EnumerationSpliterator<T> {
	enumeration: /* Java */ java::util::Enumeration /**/,
}

impl<T> EnumerationSpliterator {
	fn new(estimated_size: i64, additional_characteristics: i32, enumeration: &/* Java */ java::util::Enumeration /**/) -> org::apache::commons::lang3::stream::streams::EnumerationSpliterator {
		super(estimated_size, additional_characteristics);
		self.enumeration = Objects::requireNonNull(enumeration, "enumeration");
	}

	pub fn for_each_remaining(&self, action: &/* Java */ java::util::function::Consumer /**/) {
		while self.enumeration.hasMoreElements() {
			self.next(action);
		}
	}

	fn next(&self, action: &/* Java */ java::util::function::Consumer /**/) -> bool {
		action.accept(&self.enumeration.nextElement());
		return true;
	}

	pub fn try_advance(&self, action: &/* Java */ java::util::function::Consumer /**/) -> bool {
		return self.enumeration.hasMoreElements() && self.next(action);
	}
}

impl<T> /* Java */ java::util::Spliterator /**/ for EnumerationSpliterator<T> {}

/// A reduced, and simplified version of a {@link Stream} with failable method signatures.
/// @param <T> The streams element type.
pub struct FailableStream<T> {
	stream: /* Java */ java::util::stream::Stream /**/,
	terminated: bool,
}

impl<T> FailableStream {
	pub fn new(stream: &/* Java */ java::util::stream::Stream /**/) -> org::apache::commons::lang3::stream::streams::FailableStream {
		self.stream = stream;
	}

	/// Returns whether all elements of this stream match the provided predicate. May not evaluate the predicate on all
	/// elements if not necessary for determining the result. If the stream is empty then {@code true} is returned and the
	/// predicate is not evaluated.
	/// <p>
	/// This is a short-circuiting terminal operation.
	/// </p>
	/// Note This method evaluates the <em>universal quantification</em> of the predicate over the elements of the stream
	/// (for all x P(x)). If the stream is empty, the quantification is said to be <em>vacuously satisfied</em> and is always
	/// {@code true} (regardless of P(x)).
	/// @param predicate A non-interfering, stateless predicate to apply to elements of this stream
	/// @return {@code true} If either all elements of the stream match the provided predicate or the stream is empty,
	/// otherwise {@code false}.
	pub fn all_match(&self, predicate: &org::apache::commons::lang3::function::failable_predicate::FailablePredicate) -> bool {
		self.assert_not_terminated()?;
		return self.stream().allMatch(&Failable::as_predicate(predicate));
	}

	/// Returns whether any elements of this stream match the provided predicate. May not evaluate the predicate on all
	/// elements if not necessary for determining the result. If the stream is empty then {@code false} is returned and the
	/// predicate is not evaluated.
	/// <p>
	/// This is a short-circuiting terminal operation.
	/// </p>
	/// Note This method evaluates the <em>existential quantification</em> of the predicate over the elements of the stream
	/// (for some x P(x)).
	/// @param predicate A non-interfering, stateless predicate to apply to elements of this stream
	/// @return {@code true} if any elements of the stream match the provided predicate, otherwise {@code false}
	pub fn any_match(&self, predicate: &org::apache::commons::lang3::function::failable_predicate::FailablePredicate) -> bool {
		self.assert_not_terminated()?;
		return self.stream().anyMatch(&Failable::as_predicate(predicate));
	}

	/// Throws IllegalStateException if this stream is already terminated.
	/// @throws IllegalStateException if this stream is already terminated.
	fn assert_not_terminated(&self) /* thrown(java.lang.IllegalStateException) */ {
		if self.terminated {
			return Err(IllegalStateException::new("This stream is already terminated."));
		}
	}

	/// Performs a mutable reduction operation on the elements of this stream using a {@link Collector}. A {@link Collector}
	/// encapsulates the functions used as arguments to {@link #collect(Supplier, BiConsumer, BiConsumer)}, allowing for
	/// reuse of collection strategies and composition of collect operations such as multiple-level grouping or partitioning.
	/// <p>
	/// If the underlying stream is parallel, and the {@link Collector} is concurrent, and either the stream is unordered or
	/// the collector is unordered, then a concurrent reduction will be performed (see {@link Collector} for details on
	/// concurrent reduction.)
	/// </p>
	/// <p>
	/// This is a terminal operation.
	/// </p>
	/// <p>
	/// When executed in parallel, multiple intermediate results may be instantiated, populated, and merged so as to maintain
	/// isolation of mutable data structures. Therefore, even when executed in parallel with non-thread-safe data structures
	/// (such as {@link ArrayList}), no additional synchronization is needed for a parallel reduction.
	/// </p>
	/// Note The following will accumulate strings into an ArrayList:
	/// <pre>
	/// {@code
	/// List<String> asList = stringStream.collect(Collectors.toList());
	/// }
	/// </pre>
	/// <p>
	/// The following will classify {@code Person} objects by city:
	/// </p>
	/// <pre>
	/// {@code
	/// Map<String, List<Person>> peopleByCity = personStream.collect(Collectors.groupingBy(Person::getCity));
	/// }
	/// </pre>
	/// <p>
	/// The following will classify {@code Person} objects by state and city, cascading two {@link Collector}s together:
	/// </p>
	/// <pre>
	/// {@code
	/// Map<String, Map<String, List<Person>>> peopleByStateAndCity = personStream
	/// .collect(Collectors.groupingBy(Person::getState, Collectors.groupingBy(Person::getCity)));
	/// }
	/// </pre>
	/// @param <R> the type of the result
	/// @param <A> the intermediate accumulation type of the {@link Collector}
	/// @param collector the {@link Collector} describing the reduction
	/// @return the result of the reduction
	/// @see #collect(Supplier, BiConsumer, BiConsumer)
	/// @see Collectors
	pub fn collect<A, R>(&self, collector: &/* Java */ java::util::stream::Collector /**/) -> R {
		self.make_terminated();
		return self.stream().collect(collector);
	}

	/// Performs a mutable reduction operation on the elements of this FailableStream. A mutable reduction is one in which
	/// the reduced value is a mutable result container, such as an {@link ArrayList}, and elements are incorporated by
	/// updating the state of the result rather than by replacing the result. This produces a result equivalent to:
	/// <pre>
	/// {@code
	/// R result = supplier.get();
	/// for (T element : this stream)
	/// accumulator.accept(result, element);
	/// return result;
	/// }
	/// </pre>
	/// <p>
	/// Like {@link #reduce(Object, BinaryOperator)}, {@code collect} operations can be parallelized without requiring
	/// additional synchronization.
	/// </p>
	/// <p>
	/// This is a terminal operation.
	/// </p>
	/// <p>
	/// Note There are many existing classes in the JDK whose signatures are well-suited for use with method references as
	/// arguments to {@code collect()}. For example, the following will accumulate strings into an {@link ArrayList}:
	/// </p>
	/// <pre>
	/// {@code
	/// List<String> asList = stringStream.collect(ArrayList::new, ArrayList::add, ArrayList::addAll);
	/// }
	/// </pre>
	/// <p>
	/// The following will take a stream of strings and concatenates them into a single string:
	/// </p>
	/// <pre>
	/// {@code
	/// String concat = stringStream.collect(StringBuilder::new, StringBuilder::append, StringBuilder::append).toString();
	/// }
	/// </pre>
	/// @param <R> type of the result
	/// @param <A> Type of the accumulator.
	/// @param supplier a function that creates a new result container. For a parallel execution, this function may be called
	/// multiple times and must return a fresh value each time.
	/// @param accumulator An associative, non-interfering, stateless function for incorporating an additional element into a
	/// result
	/// @param combiner An associative, non-interfering, stateless function for combining two values, which must be
	/// compatible with the accumulator function
	/// @return The result of the reduction
	pub fn collect<A, R>(&self, supplier: &/* Java */ java::util::function::Supplier /**/, accumulator: &/* Java */ java::util::function::BiConsumer /**/, combiner: &/* Java */ java::util::function::BiConsumer /**/) -> R {
		self.make_terminated();
		return self.stream().collect(supplier, accumulator, combiner);
	}

	/// Returns a FailableStream consisting of the elements of this stream that match the given FailablePredicate.
	/// <p>
	/// This is an intermediate operation.
	/// </p>
	/// @param predicate a non-interfering, stateless predicate to apply to each element to determine if it should be
	/// included.
	/// @return the new stream
	pub fn filter(&mut self, predicate: &org::apache::commons::lang3::function::failable_predicate::FailablePredicate) -> org::apache::commons::lang3::stream::streams::FailableStream {
		self.assert_not_terminated()?;
		self.stream = self.stream.filter(&Failable::as_predicate(predicate));
		return self;
	}

	/// Performs an action for each element of this stream.
	/// <p>
	/// This is a terminal operation.
	/// </p>
	/// <p>
	/// The behavior of this operation is explicitly nondeterministic. For parallel stream pipelines, this operation does
	/// <em>not</em> guarantee to respect the encounter order of the stream, as doing so would sacrifice the benefit of
	/// parallelism. For any given element, the action may be performed at whatever time and in whatever thread the library
	/// chooses. If the action accesses shared state, it is responsible for providing the required synchronization.
	/// </p>
	/// @param action a non-interfering action to perform on the elements
	pub fn for_each(&self, action: &org::apache::commons::lang3::function::failable_consumer::FailableConsumer) {
		self.make_terminated();
		self.stream().forEach(&Failable::as_consumer(action));
	}

	/// Marks this stream as terminated.
	/// @throws IllegalStateException if this stream is already terminated.
	fn make_terminated(&mut self) /* thrown(java.lang.IllegalStateException) */ {
		self.assert_not_terminated()?;
		self.terminated = true;
	}

	/// Returns a stream consisting of the results of applying the given function to the elements of this stream.
	/// <p>
	/// This is an intermediate operation.
	/// </p>
	/// @param <R> The element type of the new stream
	/// @param mapper A non-interfering, stateless function to apply to each element
	/// @return the new stream
	pub fn map<R>(&self, mapper: &org::apache::commons::lang3::function::failable_function::FailableFunction) -> org::apache::commons::lang3::stream::streams::FailableStream {
		self.assert_not_terminated()?;
		return FailableStream::new(&self.stream.map(&Failable::as_function(mapper)));
	}

	/// Performs a reduction on the elements of this stream, using the provided identity value and an associative
	/// accumulation function, and returns the reduced value. This is equivalent to:
	/// <pre>
	/// {@code
	/// T result = identity;
	/// for (T element : this stream)
	/// result = accumulator.apply(result, element)
	/// return result;
	/// }
	/// </pre>
	/// but is not constrained to execute sequentially.
	/// <p>
	/// The {@code identity} value must be an identity for the accumulator function. This means that for all {@code t},
	/// {@code accumulator.apply(identity, t)} is equal to {@code t}. The {@code accumulator} function must be an associative
	/// function.
	/// </p>
	/// <p>
	/// This is a terminal operation.
	/// </p>
	/// Note Sum, min, max, average, and string concatenation are all special cases of reduction. Summing a stream of numbers
	/// can be expressed as:
	/// <pre>
	/// {@code
	/// Integer sum = integers.reduce(0, (a, b) -> a + b);
	/// }
	/// </pre>
	/// or:
	/// <pre>
	/// {@code
	/// Integer sum = integers.reduce(0, Integer::sum);
	/// }
	/// </pre>
	/// <p>
	/// While this may seem a more roundabout way to perform an aggregation compared to simply mutating a running total in a
	/// loop, reduction operations parallelize more gracefully, without needing additional synchronization and with greatly
	/// reduced risk of data races.
	/// </p>
	/// @param identity the identity value for the accumulating function
	/// @param accumulator an associative, non-interfering, stateless function for combining two values
	/// @return the result of the reduction
	pub fn reduce(&self, identity: T, accumulator: &/* Java */ java::util::function::BinaryOperator /**/) -> T {
		self.make_terminated()?;
		return self.stream().reduce(identity, accumulator);
	}

	/// Converts the FailableStream into an equivalent stream.
	/// @return A stream, which will return the same elements, which this FailableStream would return.
	pub fn stream(&self) -> /* Java */ java::util::stream::Stream /**/ {
		return self.stream;
	}
}