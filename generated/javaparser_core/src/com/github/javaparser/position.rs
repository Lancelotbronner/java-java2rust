use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use java::util::Objects;

/// A position in a source file. Lines and columns start counting at 1.
pub struct Position {
	line: i32,
	column: i32,
}

impl Position {
	pub const FIRST_LINE: i32 = 1;

	pub const FIRST_COLUMN: i32 = 1;

	pub const ABSOLUTE_BEGIN_LINE: i32 = -1;

	pub const ABSOLUTE_END_LINE: i32 = -2;

	pub fn new(line: i32, column: i32) /* thrown(java.lang.IllegalArgumentException) */ -> crate::com::github::javaparser::position::Position {
		let mut self_ = Position {
			line: 0,
			column: 0,
		};

		if line < crate::com::github::javaparser::position::Position::ABSOLUTE_END_LINE {
			return Err(IllegalArgumentException::new("Can't position at line " + line));
		}
		if column < -1 {
			// TODO: Maybe we need an "ABSOLUTE_BEGIN_LINE" and "ABSOLUTE_END_LINE"?
			return Err(IllegalArgumentException::new("Can't position at column " + column));
		}
		self_.line = line;
		self_.column = column;
		self_
	}

	/// Convenient factory method.
	/// @deprecated Use the constructor (e.g. {@code new Position(line, column)})
	pub fn pos(line: i32, column: i32) -> crate::com::github::javaparser::position::Position {
		return Position::new(line, column);
	}

	/// @return Jump to the given column number, while retaining the current line number.
	pub fn with_column(&self, column: i32) -> crate::com::github::javaparser::position::Position {
		return Position::new(self.line, column);
	}

	/// @return Jump to the given line number, while retaining the current column number.
	pub fn with_line(&self, line: i32) -> crate::com::github::javaparser::position::Position {
		return Position::new(line, self.column);
	}

	/// @return a position that is "characters" characters more to the right than this position.
	pub fn right(&self, characters: i32) -> crate::com::github::javaparser::position::Position {
		return Position::new(self.line, self.column + characters);
	}

	/// @return a position that is on the start of the next line from this position.
	pub fn next_line(&self) -> crate::com::github::javaparser::position::Position {
		return Position::new(self.line + 1, crate::com::github::javaparser::position::Position::FIRST_COLUMN);
	}

	/// Check if the position is usable,
	/// also checks for special positions (ABSOLUTE_BEGIN_LINE and ABSOLUTE_END_LINE).
	/// Does not know what it is pointing at, so it can't check if the position is after the end of the source.
	/// @return true if the position is usable or a special position.
	pub fn valid(&self) -> bool {
		return crate::com::github::javaparser::position::Position::ABSOLUTE_END_LINE == self.line || crate::com::github::javaparser::position::Position::ABSOLUTE_BEGIN_LINE == self.line || self.line >= crate::com::github::javaparser::position::Position::FIRST_LINE && self.column >= crate::com::github::javaparser::position::Position::FIRST_COLUMN;
	}

	/// @see #valid()
	/// @return The inverse of {@link #valid()}
	pub fn invalid(&self) -> bool {
		return !self.valid();
	}

	/// @return If this position is valid, this.
	/// Otherwise, if the alternativePosition is valid, return that.
	/// Otherwise, just return this.
	pub fn or_if_invalid(&self, alternative_position: &crate::com::github::javaparser::position::Position) -> crate::com::github::javaparser::position::Position {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(alternative_position)?;
		if self.valid() {
			return self;
		}
		return if alternative_position.valid() { alternative_position } else { self };
	}

	/// @param otherPosition the other position to compare to
	/// @return true if this position is after the given position
	pub fn is_after(&self, other_position: &crate::com::github::javaparser::position::Position) -> bool {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(other_position)?;
		if self.line == other_position.line {
			return self.column > other_position.column;
		}
		return self.line > other_position.line || other_position.line == crate::com::github::javaparser::position::Position::ABSOLUTE_BEGIN_LINE;
	}

	pub fn is_after_or_equal(&self, other_position: &crate::com::github::javaparser::position::Position) -> bool {
		return self.is_after(other_position)? || self.equals(other_position);
	}

	/// @param otherPosition the other position to compare to
	/// @return true if this position is before the given position
	pub fn is_before(&self, other_position: &crate::com::github::javaparser::position::Position) -> bool {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(other_position)?;
		if self.line == other_position.line {
			return self.column < other_position.column;
		}
		return self.line < other_position.line || other_position.line == crate::com::github::javaparser::position::Position::ABSOLUTE_END_LINE;
	}

	pub fn is_before_or_equal(&self, other_position: &crate::com::github::javaparser::position::Position) -> bool {
		return self.is_before(other_position)? || self.equals(other_position);
	}

	pub fn compare_to(&self, other_position: &crate::com::github::javaparser::position::Position) -> i32 {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(other_position)?;
		if self.is_before(other_position)? {
			return -1;
		}
		if self.is_after(other_position)? {
			return 1;
		}
		return 0;
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let other_position: Position = o as Position;
		return Objects::equals(self.line, other_position.line) && Objects::equals(self.column, other_position.column);
	}

	pub fn hash_code(&self) -> i32 {
		return Objects::hash(self.line, self.column);
	}

	pub fn to_string(&self) -> java::lang::String {
		return "(line " + self.line + ",col " + self.column + ")";
	}
}

impl java::lang::Comparable for Position {}

pub static HOME: crate::com::github::javaparser::position::Position = Position::new(crate::com::github::javaparser::position::Position::FIRST_LINE, crate::com::github::javaparser::position::Position::FIRST_COLUMN);