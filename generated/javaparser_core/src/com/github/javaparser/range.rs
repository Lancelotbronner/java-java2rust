/// A range of characters in a source file, from "begin" to "end", including the characters at "begin" and "end".
pub struct Range {
	begin: crate::com::github::javaparser::position::Position,
	end: crate::com::github::javaparser::position::Position,
}

impl Range {
	pub fn new(begin: &crate::com::github::javaparser::position::Position, end: &crate::com::github::javaparser::position::Position) /* thrown(java.lang.AssertionError | java.lang.IllegalArgumentException) */ -> crate::com::github::javaparser::range::Range {
		let mut self_ = Range {
			begin: null,
			end: null,
		};

		if begin == null {
			return Err(IllegalArgumentException::new("begin can't be null"));
		}
		if end == null {
			return Err(IllegalArgumentException::new("end can't be null"));
		}
		// Force `begin` to be the position that is earliest within the document:
		if begin.is_before(end)? {
			self_.begin = begin;
			self_.end = end;
		} else {
			self_.begin = end;
			self_.end = begin;
		}
		self_
	}

	/// Create a new `Range` object using the given begin and end position.
	/// @param begin The starting position of the range.
	/// @param end   The end position of the range.
	/// @return A new `Range` object with the given start/end position.
	pub fn range(begin: &crate::com::github::javaparser::position::Position, end: &crate::com::github::javaparser::position::Position) -> crate::com::github::javaparser::range::Range {
		return Range::new(begin, end);
	}

	/// Create a new `Range` object using the given begin and end line/column values.
	/// Valid values for each parameter are per the constructor of{@link Position}.
	/// @param beginLine   The start line of the range.
	/// @param beginColumn The start line column of the range.
	/// @param endLine     The end line of the range.
	/// @param endColumn   The end column of the range.
	/// @return A new `Range` object with the given start/end position.
	pub fn range(begin_line: i32, begin_column: i32, end_line: i32, end_column: i32) -> crate::com::github::javaparser::range::Range {
		return Range::new(Position::new(begin_line, begin_column), Position::new(end_line, end_column));
	}

	/// @param beginColumn The value used to replace the current begin column number.
	/// Valid values are per the constructor of{@link Position}.
	/// @return A copy of this `Range` object, but with the begin column number replaced with the given column number.
	pub fn with_begin_column(&self, begin_column: i32) -> crate::com::github::javaparser::range::Range {
		return crate::com::github::javaparser::range::Range::range(&self.begin.with_column(begin_column), self.end);
	}

	/// @param beginLine The value used to replace the current begin line number.
	/// Valid values are per the constructor of{@link Position}.
	/// @return A copy of this `Range` object, but with the begin line number replaced with the given line number.
	pub fn with_begin_line(&self, begin_line: i32) -> crate::com::github::javaparser::range::Range {
		return crate::com::github::javaparser::range::Range::range(&self.begin.with_line(begin_line), self.end);
	}

	/// @param endColumn The value used to replace the current end column number.
	/// Valid values are per the constructor of{@link Position}.
	/// @return A copy of this `Range` object, but with the end column number replaced with the given line column.
	pub fn with_end_column(&self, end_column: i32) -> crate::com::github::javaparser::range::Range {
		return crate::com::github::javaparser::range::Range::range(self.begin, &self.end.with_column(end_column));
	}

	/// @param endLine The value used to replace the current end line number.
	/// Valid values are per the constructor of{@link Position}.
	/// @return A copy of this `Range` object, but with the end line number replaced with the given line number.
	pub fn with_end_line(&self, end_line: i32) -> crate::com::github::javaparser::range::Range {
		return crate::com::github::javaparser::range::Range::range(self.begin, &self.end.with_line(end_line));
	}

	/// @param begin The value used to replace the current begin position.
	/// @return A copy of this `Range` object, but with the begin position replaced with the given position.
	pub fn with_begin(&self, begin: &crate::com::github::javaparser::position::Position) -> crate::com::github::javaparser::range::Range {
		return crate::com::github::javaparser::range::Range::range(begin, self.end);
	}

	/// @param end The value used to replace the current end position.
	/// @return A copy of this `Range` object, but with the end position replaced with the given position.
	pub fn with_end(&self, end: &crate::com::github::javaparser::position::Position) -> crate::com::github::javaparser::range::Range {
		return crate::com::github::javaparser::range::Range::range(self.begin, end);
	}

	/// Does this loosely contain the other range?
	/// <p>
	/// As {@link #strictlyContains(Range)}, but also allow ranges which have an equal start and/or end position.
	/// In these cases, the `other` range is not strictly "inside" of this range.
	pub fn contains(&self, other: &crate::com::github::javaparser::range::Range) -> bool {
		let begin_result: bool = (self.begin.is_before_or_equal(other.begin)?);
		if !begin_result {
			return false;
		}
		return self.end.is_after_or_equal(other.end)?;
	}

	/// Does this loosely contain the other range?
	/// <p>
	/// As {@link #strictlyContains(Position)}, but a position that is on the "edge" of this range will also pass.
	/// <p>
	/// For example, if the given position is equal to the start or end position of this range.
	/// In these cases, the `other` range is not strictly "inside" of this range.
	pub fn contains(&self, position: &crate::com::github::javaparser::position::Position) -> bool {
		return self.strictly_contains(position) || self.begin.equals(position) || self.end.equals(position);
	}

	/// Does this strictly contain the other range?
	/// <p>
	/// It means that this has to be larger than other and it has to start before other and end after other.
	pub fn strictly_contains(&self, other: &crate::com::github::javaparser::range::Range) -> bool {
		let begin_result: bool = (self.begin.is_before(other.begin)?);
		let end_result: bool = (self.end.is_after(other.end)?);
		return begin_result && end_result;
	}

	/// Does this strictly contain position.
	/// <p>
	/// It means that the position is after the begin of this range and before the end of this range.
	pub fn strictly_contains(&self, position: &crate::com::github::javaparser::position::Position) -> bool {
		return position.is_after(self.begin)? && position.is_before(self.end)?;
	}

	/// Does the other 'Range' overlap with this 'Range'?
	/// <p>
	/// If two ranges overlap, this range or the other range contains the begin or the end of the other range.
	/// <p>
	/// Note that if the ends are "touching" (i.e. a begin position == end position), this counts as an overlap
	/// because the positions refer to characters, as opposed to boundary between characters.
	/// <p>
	/// For example, there is an overlap at "C" in the following ranges, with "C" existing within both ranges:
	/// <pre>
	/// Range 1: ABC
	/// Range 2:   CDE</pre>
	pub fn overlaps_with(&self, other: &crate::com::github::javaparser::range::Range) -> bool {
		return (self.contains(other.begin) || self.contains(other.end)) || (other.contains(self.begin) || other.contains(self.end));
	}

	/// @param position The position to compare against.
	/// @return True if the end of this range is before (but not equal to) the given position to compare against.
	pub fn is_before(&self, position: &crate::com::github::javaparser::position::Position) -> bool {
		return self.end.is_before(position)?;
	}

	/// @param other The range to compare against.
	/// @return True if the end of this range is before (but not equal to) the given position to compare against.
	pub fn is_before(&self, other: &crate::com::github::javaparser::range::Range) -> bool {
		return self.end.is_before(other.begin)?;
	}

	/// @param position The position to compare against.
	/// @return True if the start of this range is after (but not equal to) the given position to compare against.
	pub fn is_after(&self, position: &crate::com::github::javaparser::position::Position) -> bool {
		return self.begin.is_after(position)?;
	}

	/// @param other The range to compare against.
	/// @return True if the start of this range is after (but not equal to) the given position to compare against.
	pub fn is_after(&self, other: &crate::com::github::javaparser::range::Range) -> bool {
		return self.begin.is_after(other.end)?;
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let range: Range = o as Range;
		return self.begin.equals(range.begin) && self.end.equals(range.end);
	}

	pub fn hash_code(&self) -> i32 {
		return 31 * self.begin.hash_code() + self.end.hash_code();
	}

	pub fn to_string(&self) -> java::lang::String {
		return self.begin + "-" + self.end;
	}

	/// @return The number of lines that this range represents.
	/// <p>
	/// If the start line and end line are the same, this range is limited to just one line.
	pub fn get_line_count(&self) -> i32 {
		return self.end.line - self.begin.line + 1;
	}
}