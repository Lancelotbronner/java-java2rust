use crate::org::apache::commons::lang3::util::*;
use java::lang::*;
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
	base: StringTokenizer,
}

impl IterableStringTokenizer {
	pub fn new(str: &String) -> IterableStringTokenizer {
		IterableStringTokenizer {
			base: StringTokenizer::new(str),
		}
	}

	pub fn new(str: &String, delim: &String) -> IterableStringTokenizer {
		IterableStringTokenizer {
			base: StringTokenizer::new(str, delim),
		}
	}

	pub fn new(str: &String, delim: &String, return_delims: bool) -> IterableStringTokenizer {
		IterableStringTokenizer {
			base: StringTokenizer::new(str, delim, return_delims),
		}
	}

	pub fn iterator(&self) -> Iterator {
		return Anon::new();
	}

	/// Returns a new {@code String[]} containing the tokenizer elements.
	/// @return a new {@code String[]}.
	pub fn to_array(&self) -> &[String] {
		return self.to_list().toArray(crate::org::apache::commons::lang3::array_utils::EMPTY_STRING_ARRAY);
	}

	/// Returns a new {@link List} containing the tokenizer elements.
	/// @return a new {@link List}.
	pub fn to_list(&self) -> List {
		/* final */ let list: List = ArrayList::new();
		self.forEach(list::add);
		return list;
	}

	/// Returns a sequential stream on this Iterable instance.
	/// @return a sequential stream on this Iterable instance.
	pub fn to_stream(&self) -> Stream {
		return StreamSupport::stream(&self.spliterator(), false);
	}
}

impl Iterable for IterableStringTokenizer {}

impl java::util::Enumeration for IterableStringTokenizer {}

struct Anon;

impl Anon {
	pub fn has_next(&self) -> bool {
		return self.hasMoreElements();
	}

	pub fn next(&self) -> String {
		return Objects::toString(&self.nextElement(), null);
	}
}