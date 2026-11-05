use java::io::Serializable;
use java::util::Iterator;
use java::util::NoSuchElementException;
use java::util::Objects;

// to depend on Range.
struct CharRange {
	start: u16,
	end: u16,
	negated: bool,
	i_to_string: java::lang::String,
}

impl CharRange {
	const serialVersionUID: i64 = 8270183163158333422;

	/// Constructs a {@link CharRange} over a single character.
	/// @param ch  only character in this range
	/// @return the new CharRange object
	/// @since 2.5
	pub fn is(ch: u16) -> crate::org::apache::commons::lang3::char_range::CharRange {
		return CharRange::new(ch, ch, false);
	}

	/// Constructs a {@link CharRange} over a set of characters.
	/// <p>If start and end are in the wrong order, they are reversed.
	/// Thus {@code a-e} is the same as {@code e-a}.</p>
	/// @param start  first character, inclusive, in this range
	/// @param end  last character, inclusive, in this range
	/// @return the new CharRange object
	/// @since 2.5
	pub fn is_in(start: u16, end: u16) -> crate::org::apache::commons::lang3::char_range::CharRange {
		return CharRange::new(start, end, false);
	}

	/// Constructs a negated {@link CharRange} over a single character.
	/// <p>A negated range includes everything except that defined by the
	/// single character.</p>
	/// @param ch  only character in this range
	/// @return the new CharRange object
	/// @since 2.5
	pub fn is_not(ch: u16) -> crate::org::apache::commons::lang3::char_range::CharRange {
		return CharRange::new(ch, ch, true);
	}

	/// Constructs a negated {@link CharRange} over a set of characters.
	/// <p>A negated range includes everything except that defined by the
	/// start and end characters.</p>
	/// <p>If start and end are in the wrong order, they are reversed.
	/// Thus {@code a-e} is the same as {@code e-a}.</p>
	/// @param start  first character, inclusive, in this range
	/// @param end  last character, inclusive, in this range
	/// @return the new CharRange object
	/// @since 2.5
	pub fn is_not_in(start: u16, end: u16) -> crate::org::apache::commons::lang3::char_range::CharRange {
		return CharRange::new(start, end, true);
	}

	fn new(mut start: u16, mut end: u16, negated: bool) -> crate::org::apache::commons::lang3::char_range::CharRange {
		let mut self_ = CharRange {
			start: 0,
			end: 0,
			negated: false,
			i_to_string: null,
		};

		if start > end {
			/* final */ let temp: char = start;
			start = end;
			end = temp;
		}
		self_.start = start;
		self_.end = end;
		self_.negated = negated;
		self_
	}

	// Contains
	/// Is the character specified contained in this range.
	/// @param ch  the character to check
	/// @return {@code true} if this range contains the input character
	pub fn contains(&self, ch: u16) -> bool {
		return (ch >= self.start && ch <= self.end) != self.negated;
	}

	/// Are all the characters of the passed in range contained in
	/// this range.
	/// @param range  the range to check against
	/// @return {@code true} if this range entirely contains the input range
	/// @throws NullPointerException if {@code null} input
	pub fn contains(&self, range: &crate::org::apache::commons::lang3::char_range::CharRange) -> bool {
		Objects::requireNonNull(range, "range");
		if self.negated {
			if range.negated {
				return self.start >= range.start && self.end <= range.end;
			}
			return range.end < self.start || range.start > self.end;
		}
		if range.negated {
			return self.start == 0 && self.end == Character::MAX_VALUE;
		}
		return self.start <= range.start && self.end >= range.end;
	}

	// Basics
	/// Compares two CharRange objects, returning true if they represent
	/// exactly the same range of characters defined in the same way.
	/// @param obj  the object to compare to
	/// @return true if equal
	pub fn equals(&self, obj: &java::lang::Object) -> bool {
		if obj == self {
			return true;
		}
		if !(java::lang::instance_of::<CharRange>(obj)) {
			return false;
		}
		/* final */ let other: CharRange = obj as CharRange;
		return self.start == other.start && self.end == other.end && self.negated == other.negated;
	}

	/// Gets the end character for this character range.
	/// @return the end char (inclusive)
	pub fn get_end(&self) -> u16 {
		return self.end;
	}

	// Accessors
	/// Gets the start character for this character range.
	/// @return the start char (inclusive)
	pub fn get_start(&self) -> u16 {
		return self.start;
	}

	/// Gets a hashCode compatible with the equals method.
	/// @return a suitable hashCode
	pub fn hash_code(&self) -> i32 {
		return 83 + self.start + 7 * self.end + (if self.negated { 1 } else { 0 });
	}

	/// Is this {@link CharRange} negated.
	/// <p>A negated range includes everything except that defined by the
	/// start and end characters.</p>
	/// @return {@code true} if negated
	pub fn is_negated(&self) -> bool {
		return self.negated;
	}

	/// Returns an iterator which can be used to walk through the characters described by this range.
	/// <p>#NotThreadSafe# the iterator is not thread-safe</p>
	/// @return an iterator to the chars represented by this range
	/// @since 2.5
	pub fn iterator(&self) -> java::util::Iterator {
		return CharacterIterator::new(self);
	}

	/// Gets a string representation of the character range.
	/// @return string representation of this range
	pub fn to_string(&mut self) -> java::lang::String {
		if self.i_to_string == null {
			/* final */ let buf: StringBuilder = StringBuilder::new(4);
			if self.is_negated() {
				buf.append('^');
			}
			buf.append(self.start);
			if self.start != self.end {
				buf.append('-');
				buf.append(self.end);
			}
			self.i_to_string = buf.toString();
		}
		return self.i_to_string;
	}
}

impl java::lang::Iterable for CharRange {}

impl java::io::Serializable for CharRange {}

static EMPTY_ARRAY: &[crate::org::apache::commons::lang3::char_range::CharRange] = ;

/// Character {@link Iterator}.
/// <p>#NotThreadSafe#</p>
struct CharacterIterator {
	current: u16,
	range: crate::org::apache::commons::lang3::char_range::CharRange,
	has_next: bool,
}

impl CharacterIterator {
	fn new(r: &crate::org::apache::commons::lang3::char_range::CharRange) -> crate::org::apache::commons::lang3::char_range::CharacterIterator {
		let mut self_ = CharacterIterator {
			current: 0,
			range: null,
			has_next: false,
		};

		self_.range = r;
		self_.has_next = true;
		if self_.range.negated {
			if self_.range.start == 0 {
				if self_.range.end == Character::MAX_VALUE {
					// This range is an empty set
					self_.has_next = false;
				} else {
					self_.current = (self_.range.end + 1) as char;
				}
			} else {
				self_.current = 0;
			}
		} else {
			self_.current = self_.range.start;
		}
		self_
	}

	/// Has the iterator not reached the end character yet?
	/// @return {@code true} if the iterator has yet to reach the character date
	pub fn has_next(&self) -> bool {
		return self.has_next;
	}

	/// Returns the next character in the iteration
	/// @return {@link Character} for the next character
	pub fn next(&mut self) -> java::lang::Character {
		if !self.has_next {
			return Err(NoSuchElementException::new());
		}
		/* final */ let cur: char = self.current;
		self.prepare_next();
		return Character::valueOf(cur);
	}

	/// Prepares the next character in the range.
	fn prepare_next(&mut self) {
		if self.range.negated {
			if self.current == Character::MAX_VALUE {
				self.has_next = false;
			} else if self.current + 1 == self.range.start {
				if self.range.end == Character::MAX_VALUE {
					self.has_next = false;
				} else {
					self.current = (self.range.end + 1) as char;
				}
			} else {
				self.current = (self.current + 1) as char;
			}
		} else if self.current < self.range.end {
			self.current = (self.current + 1) as char;
		} else {
			self.has_next = false;
		}
	}

	/// Always throws UnsupportedOperationException.
	/// @throws UnsupportedOperationException Always thrown.
	/// @see java.util.Iterator#remove()
	pub fn remove(&self) /* thrown(java.lang.UnsupportedOperationException) */ {
		return Err(UnsupportedOperationException::new());
	}
}

impl java::util::Iterator for CharacterIterator {}