use java::util::ArrayList;
use java::util::Iterator;
use java::util::List;
use java::util::Objects;
use java::util::StringTokenizer;
use java::util::stream::Stream;
use java::util::stream::StreamSupport;
use crate::org::apache::commons::lang3::array_utils::ArrayUtils;

/// A {@link StringTokenizer} that implements {@link Iterable}{@code <String>} and conversion methods {@link #toList()} and {@link #toStream()}.
/// @since 3.18.0
pub struct IterableStringTokenizer {
	base: java::util::StringTokenizer,
}

impl IterableStringTokenizer {
	pub fn new(str: &java::lang::String) -> crate::org::apache::commons::lang3::util::iterable_string_tokenizer::IterableStringTokenizer {
		let mut self_ = IterableStringTokenizer {
			base: StringTokenizer::new(str),
		};
		self_
	}

	pub fn new(str: &java::lang::String, delim: &java::lang::String) -> crate::org::apache::commons::lang3::util::iterable_string_tokenizer::IterableStringTokenizer {
		let mut self_ = IterableStringTokenizer {
			base: StringTokenizer::new(str, delim),
		};
		self_
	}

	pub fn new(str: &java::lang::String, delim: &java::lang::String, return_delims: bool) -> crate::org::apache::commons::lang3::util::iterable_string_tokenizer::IterableStringTokenizer {
		let mut self_ = IterableStringTokenizer {
			base: StringTokenizer::new(str, delim, return_delims),
		};
		self_
	}

	pub fn iterator(&self) -> java::util::Iterator {
		return Anon::new();
	}

	/// Returns a new {@code String[]} containing the tokenizer elements.
	/// @return a new {@code String[]}.
	pub fn to_array(&self) -> &[java::lang::String] {
		return self.to_list().toArray(crate::org::apache::commons::lang3::array_utils::ArrayUtils::EMPTY_STRING_ARRAY);
	}

	/// Returns a new {@link List} containing the tokenizer elements.
	/// @return a new {@link List}.
	pub fn to_list(&self) -> java::util::List {
		/* final */ let list: List = ArrayList::new();
		self.forEach(list::add);
		return list;
	}

	/// Returns a sequential stream on this Iterable instance.
	/// @return a sequential stream on this Iterable instance.
	pub fn to_stream(&self) -> java::util::stream::Stream {
		return StreamSupport::stream(&self.spliterator(), false);
	}
}

impl java::lang::Iterable for IterableStringTokenizer {}

impl java::util::Enumeration for IterableStringTokenizer {}

struct Anon;

impl Anon {
	pub fn has_next(&self) -> bool {
		return self.hasMoreElements();
	}

	pub fn next(&self) -> java::lang::String {
		return Objects::toString(&self.nextElement(), null);
	}
}