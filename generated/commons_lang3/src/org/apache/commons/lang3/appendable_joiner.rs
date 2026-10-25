use java::io::IOException;
use java::util::Iterator;
use java::util::StringJoiner;
use java::util::function::Supplier;
use crate::org::apache::commons::lang3::exception::UncheckedException;
use crate::org::apache::commons::lang3::function::FailableBiConsumer;

/// Joins an array or {@link Iterable} into an existing {@link Appendable} like a {@link StringBuilder}; with the goal for call sites to avoid creating
/// intermediary Strings. This is like {@link String#join(CharSequence, CharSequence...)}, {@link String#join(CharSequence, Iterable)}, and {@link StringJoiner}.
/// <p>
/// Keep an instance in a (static) variable for efficient joining into an {@link Appendable} or {@link StringBuilder} without creating temporary Strings.
/// </p>
/// <p>
/// Use the builder and instance methods to reuse the same kind of joining prefix, suffix, delimiter, and string conversion.
/// </p>
/// <p>
/// For example:
/// </p>
/// <pre>{@code
/// // A reuseable instance
/// private static final AppendableJoiner<Object> JOINER = AppendableJoiner.builder()
/// .setPrefix("[")
/// .setSuffix("]")
/// .setDelimiter(", ")
/// .get();
/// }
/// ...
/// // Builds straight into a StringBuilder:
/// StringBuilder sbuilder = new StringBuilder("1");
/// JOINER.join(sbuilder, "A", "B");
/// sbuilder.append("2");
/// JOINER.join(sbuilder, "C", "D");
/// sbuilder.append("3");
/// // Returns "1[A, B]2[C, D]3"
/// return sbuilder.toString();
/// }</pre>
/// <p>
/// To provide a custom Object element to {@link CharSequence} converter, call {@link Builder#setElementAppender(FailableBiConsumer)}, for example:
/// </p>
/// <pre>{@code
/// private static final AppendableJoiner<Item> JOINER = AppendableJoiner.builder()
/// .setElementAppender(e -> (a, e) -> a.append(e.getFoo())
/// a.append(e.getBar())
/// a.append('!'))
/// ...
/// .get();
/// }
/// }</pre>
/// <p>
/// This class is immutable and thread-safe.
/// </p>
/// @param <T> the type of elements to join.
/// @see Appendable
/// @see StringBuilder
/// @see String#join(CharSequence, CharSequence...)
/// @see String#join(CharSequence, Iterable)
/// @see StringJoiner
/// @since 3.15.0
pub struct AppendableJoiner<T> {
	prefix: /* Java */ java::lang::CharSequence /**/,
	suffix: /* Java */ java::lang::CharSequence /**/,
	delimiter: /* Java */ java::lang::CharSequence /**/,
	appender: org::apache::commons::lang3::function::failable_bi_consumer::FailableBiConsumer,
}

impl<T> AppendableJoiner {
	/// Creates a new builder.
	/// @param <T> The type of elements.
	/// @return a new builder.
	pub fn builder<T>() -> org::apache::commons::lang3::appendable_joiner::Builder {
		return Builder::new();
	}

	/// Could be public in the future, in some form.
	fn join_a<A: /* Java */ java::lang::Appendable /**/, T>(appendable: A, prefix: &/* Java */ java::lang::CharSequence /**/, suffix: &/* Java */ java::lang::CharSequence /**/, delimiter: &/* Java */ java::lang::CharSequence /**/, appender: &org::apache::commons::lang3::function::failable_bi_consumer::FailableBiConsumer, elements: &[T]) -> A {
		return org::apache::commons::lang3::appendable_joiner::AppendableJoiner::join_array(appendable, prefix, suffix, delimiter, appender, elements);
	}

	fn join_array<A: /* Java */ java::lang::Appendable /**/, T>(appendable: A, prefix: &/* Java */ java::lang::CharSequence /**/, suffix: &/* Java */ java::lang::CharSequence /**/, delimiter: &/* Java */ java::lang::CharSequence /**/, appender: &org::apache::commons::lang3::function::failable_bi_consumer::FailableBiConsumer, elements: &[T]) -> A {
		appendable.append(prefix);
		if elements != null {
			if elements.length > 0 {
				appender.accept(appendable, elements[0]);
			}
			for i in 1..elements.length {
				appendable.append(delimiter);
				appender.accept(appendable, elements[i]);
			}
		}
		appendable.append(suffix);
		return appendable;
	}

	/// Could be public in the future, in some form.
	fn join_i<T>(string_builder: &/* Java */ java::lang::StringBuilder /**/, prefix: &/* Java */ java::lang::CharSequence /**/, suffix: &/* Java */ java::lang::CharSequence /**/, delimiter: &/* Java */ java::lang::CharSequence /**/, appender: &org::apache::commons::lang3::function::failable_bi_consumer::FailableBiConsumer, elements: &/* Java */ java::lang::Iterable /**/) -> /* Java */ java::lang::StringBuilder /**/ {
		let r0 = 'try0: {
			return org::apache::commons::lang3::appendable_joiner::AppendableJoiner::join_iterable(string_builder, prefix, suffix, delimiter, appender, elements);
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ IOException) => {
				// Cannot happen with a StringBuilder.
				break 'try0 Err(UncheckedException::new(e));
			},
			Err(_) => (),
			Ok(_) => {
				return org::apache::commons::lang3::appendable_joiner::AppendableJoiner::join_iterable(string_builder, prefix, suffix, delimiter, appender, elements);
			}
		}
	}

	fn join_iterable<A: /* Java */ java::lang::Appendable /**/, T>(appendable: A, prefix: &/* Java */ java::lang::CharSequence /**/, suffix: &/* Java */ java::lang::CharSequence /**/, delimiter: &/* Java */ java::lang::CharSequence /**/, appender: &org::apache::commons::lang3::function::failable_bi_consumer::FailableBiConsumer, elements: &/* Java */ java::lang::Iterable /**/) -> A {
		appendable.append(prefix);
		if elements != null {
			/* final */ let iterator: Iterator<T> = elements.iterator();
			if iterator.hasNext() {
				appender.accept(appendable, &iterator.next());
			}
			while iterator.hasNext() {
				appendable.append(delimiter);
				appender.accept(appendable, &iterator.next());
			}
		}
		appendable.append(suffix);
		return appendable;
	}

	/// Could be public in the future, in some form.
	fn join_s_b<T>(string_builder: &/* Java */ java::lang::StringBuilder /**/, prefix: &/* Java */ java::lang::CharSequence /**/, suffix: &/* Java */ java::lang::CharSequence /**/, delimiter: &/* Java */ java::lang::CharSequence /**/, appender: &org::apache::commons::lang3::function::failable_bi_consumer::FailableBiConsumer, elements: &[T]) -> /* Java */ java::lang::StringBuilder /**/ {
		let r0 = 'try0: {
			return match org::apache::commons::lang3::appendable_joiner::AppendableJoiner::join_array(string_builder, prefix, suffix, delimiter, appender, elements) {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			};
			break 'try0 Ok(());
		};
		match r0 {
			Err(e @ IOException) => {
				// Cannot happen with a StringBuilder.
				break 'try0 Err(UncheckedException::new(e));
			},
			Err(_) => (),
			Ok(_) => {
				return org::apache::commons::lang3::appendable_joiner::AppendableJoiner::join_array(string_builder, prefix, suffix, delimiter, appender, elements)?;
			}
		}
	}

	fn non_null(value: &/* Java */ java::lang::CharSequence /**/) -> /* Java */ java::lang::CharSequence /**/ {
		return if value != null { value } else { StringUtils::EMPTY };
	}

	fn new(prefix: &/* Java */ java::lang::CharSequence /**/, suffix: &/* Java */ java::lang::CharSequence /**/, delimiter: &/* Java */ java::lang::CharSequence /**/, appender: &org::apache::commons::lang3::function::failable_bi_consumer::FailableBiConsumer) -> org::apache::commons::lang3::appendable_joiner::AppendableJoiner {
		self.prefix = org::apache::commons::lang3::appendable_joiner::AppendableJoiner::non_null(prefix);
		self.suffix = org::apache::commons::lang3::appendable_joiner::AppendableJoiner::non_null(suffix);
		self.delimiter = org::apache::commons::lang3::appendable_joiner::AppendableJoiner::non_null(delimiter);
		self.appender = if appender != null { appender } else { |a, e| a.append(&String.value_of(e)) };
	}

	/// Joins stringified objects from the given Iterable into a StringBuilder.
	/// @param stringBuilder The target.
	/// @param elements      The source.
	/// @return The given StringBuilder.
	pub fn join(&self, string_builder: &/* Java */ java::lang::StringBuilder /**/, elements: &/* Java */ java::lang::Iterable /**/) -> /* Java */ java::lang::StringBuilder /**/ {
		return org::apache::commons::lang3::appendable_joiner::AppendableJoiner::join_i(string_builder, self.prefix, self.suffix, self.delimiter, self.appender, elements)?;
	}

	/// Joins stringified objects from the given array into a StringBuilder.
	/// @param stringBuilder The target.
	/// @param elements      The source.
	/// @return the given target StringBuilder.
	pub fn join(&self, string_builder: &/* Java */ java::lang::StringBuilder /**/, elements: &[T]) -> /* Java */ java::lang::StringBuilder /**/ {
		return org::apache::commons::lang3::appendable_joiner::AppendableJoiner::join_s_b(string_builder, self.prefix, self.suffix, self.delimiter, self.appender, elements)?;
	}

	/// Joins stringified objects from the given Iterable into an Appendable.
	/// @param <A>        the Appendable type.
	/// @param appendable The target.
	/// @param elements   The source.
	/// @return The given StringBuilder.
	/// @throws IOException If an I/O error occurs
	pub fn join_a<A: /* Java */ java::lang::Appendable /**/>(&self, appendable: A, elements: &/* Java */ java::lang::Iterable /**/) -> A {
		return org::apache::commons::lang3::appendable_joiner::AppendableJoiner::join_iterable(appendable, self.prefix, self.suffix, self.delimiter, self.appender, elements)?;
	}

	/// Joins stringified objects from the given array into an Appendable.
	/// @param <A>        the Appendable type.
	/// @param appendable The target.
	/// @param elements   The source.
	/// @return The given StringBuilder.
	/// @throws IOException If an I/O error occurs
	pub fn join_a<A: /* Java */ java::lang::Appendable /**/>(&self, appendable: A, elements: &[T]) -> A {
		return org::apache::commons::lang3::appendable_joiner::AppendableJoiner::join_a(appendable, self.prefix, self.suffix, self.delimiter, self.appender, elements)?;
	}
}

/// Builds instances of {@link AppendableJoiner}.
/// @param <T> the type of elements to join.
pub struct Builder<T> {
	prefix: /* Java */ java::lang::CharSequence /**/,
	suffix: /* Java */ java::lang::CharSequence /**/,
	delimiter: /* Java */ java::lang::CharSequence /**/,
	appender: org::apache::commons::lang3::function::failable_bi_consumer::FailableBiConsumer,
}

impl<T> Builder {
	fn new() -> org::apache::commons::lang3::appendable_joiner::Builder {// empty
	}

	/// Gets a new instance of {@link AppendableJoiner}.
	pub fn get(&self) -> org::apache::commons::lang3::appendable_joiner::AppendableJoiner {
		return AppendableJoiner::new(self.prefix, self.suffix, self.delimiter, self.appender);
	}

	/// Sets the delimiter that separates each element.
	/// @param delimiter The delimiter that separates each element.
	/// @return {@code this} instance.
	pub fn set_delimiter(&mut self, delimiter: &/* Java */ java::lang::CharSequence /**/) -> org::apache::commons::lang3::appendable_joiner::Builder {
		self.delimiter = delimiter;
		return self;
	}

	/// Sets the consumer used to render each element of type {@code T} onto an {@link Appendable}.
	/// @param appender The consumer used to render each element of type {@code T} onto an {@link Appendable}.
	/// @return {@code this} instance.
	pub fn set_element_appender(&mut self, appender: &org::apache::commons::lang3::function::failable_bi_consumer::FailableBiConsumer) -> org::apache::commons::lang3::appendable_joiner::Builder {
		self.appender = appender;
		return self;
	}

	/// Sets the sequence of characters to be used at the beginning.
	/// @param prefix The sequence of characters to be used at the beginning.
	/// @return {@code this} instance.
	pub fn set_prefix(&mut self, prefix: &/* Java */ java::lang::CharSequence /**/) -> org::apache::commons::lang3::appendable_joiner::Builder {
		self.prefix = prefix;
		return self;
	}

	/// Sets the sequence of characters to be used at the end.
	/// @param suffix The sequence of characters to be used at the end.
	/// @return {@code this} instance.
	pub fn set_suffix(&mut self, suffix: &/* Java */ java::lang::CharSequence /**/) -> org::apache::commons::lang3::appendable_joiner::Builder {
		self.suffix = suffix;
		return self;
	}
}

impl<T> /* Java */ java::util::function::Supplier /**/ for Builder<T> {}