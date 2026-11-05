use java::io::IOException;
use java::util::ArrayList;
use java::util::Collections;
use java::util::List;

/// {@link Provider} un-escaping unicode escape sequences in the input sequence.
pub struct UnicodeEscapeProcessingProvider {
	_data: &[u16],
	_len: i32,
	_pos: i32,
	_backslash_seen: bool,
	_input_line: crate::com::github::javaparser::unicode_escape_processing_provider::LineCounter,
	_output_line: crate::com::github::javaparser::unicode_escape_processing_provider::LineCounter,
	_mapping_builder: crate::com::github::javaparser::unicode_escape_processing_provider::PositionMappingBuilder,
	_input: crate::com::github::javaparser::provider::Provider,
}

impl UnicodeEscapeProcessingProvider {
	const LF: u16 = '\n';

	const CR: u16 = '\r';

	const BACKSLASH: u16 = '\\';

	const EOF: i32 = -1;

	pub fn new(input: &crate::com::github::javaparser::provider::Provider) -> crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider {
		let mut self_ = UnicodeEscapeProcessingProvider::new(2048, input);
		self_
	}

	pub fn new(buffer_size: i32, input: &crate::com::github::javaparser::provider::Provider) -> crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider {
		let mut self_ = UnicodeEscapeProcessingProvider {
			_data: null,
			_len: 0,
			_pos: 0,
			_backslash_seen: false,
			_input_line: null,
			_output_line: null,
			_mapping_builder: null,
			_input: null,
		};

		self_._input = input;
		self_._data = &[None; buffer_size];
		self_
	}

	/// The {@link LineCounter} of the input file.
	pub fn get_input_counter(&self) -> crate::com::github::javaparser::unicode_escape_processing_provider::LineCounter {
		return self._inputLine;
	}

	/// The {@link LineCounter} of the output file.
	pub fn get_output_counter(&self) -> crate::com::github::javaparser::unicode_escape_processing_provider::LineCounter {
		return self._outputLine;
	}

	pub fn read(&mut self, buffer: &[u16], offset: i32, len: i32) -> i32 {
		let mut pos: i32 = offset;
		let stop: i32 = offset + len;
		while pos < stop {
			let ch: i32 = self._outputLine.process(&self.next_output_char());
			if ch < 0 {
				if pos == offset {
					// Nothing read yet, this is the end of the stream.
					return crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider::EOF;
				}
				break;
			}
			self._mappingBuilder.update();
			buffer[{ let pos_ = pos; pos += 1; pos_ }] = ch as char;
		}
		return pos - offset;
	}

	pub fn close(&self) /* thrown(java.io.IOException) */ {
		self._input.close();
	}

	/// Produces the next un-escaped character to be written to the output.
	/// @return The next character or {@code -1} if no more characters are available.
	fn next_output_char(&mut self) -> i32 {
		let next: i32 = self.next_input_char();
		match next {
			crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider::EOF => crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider::EOF,
			crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider::BACKSLASH => {
				if self._backslashSeen {
					return self.clear_back_slash_seen(next);
				}
				return self.back_slash_seen();
			},
			_ => self.clear_back_slash_seen(next),
		}
	}

	fn clear_back_slash_seen(&mut self, next: i32) -> i32 {
		self._backslashSeen = false;
		return next;
	}

	fn back_slash_seen(&mut self) -> i32 {
		self._backslashSeen = true;
		let next: i32 = self.next_input_char();
		match next {
			crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider::EOF => crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider::BACKSLASH,
			'u' => self.unicode_start_seen(),
			_ => {
				self.push_back(next);
				return crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider::BACKSLASH;
			}
		}
	}

	fn unicode_start_seen(&mut self) -> i32 {
		let mut u_cnt: i32 = 1;
		while true {
			let next: i32 = self.next_input_char();
			match next {
				crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider::EOF => {
					self.push_back_us(u_cnt);
					return crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider::BACKSLASH;
				},
				'u' => {
					u_cnt += 1;
					continue;
				},
				_ => self.read_digits(u_cnt, next),
			}
		}
	}

	fn read_digits(&mut self, u_cnt: i32, next3: i32) -> i32 {
		let digit3: i32 = crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider::digit(next3);
		if digit3 < 0 {
			self.push_back(next3);
			self.push_back_us(u_cnt);
			return crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider::BACKSLASH;
		}
		let next2: i32 = self.next_input_char();
		let digit2: i32 = crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider::digit(next2);
		if digit2 < 0 {
			self.push_back(next2);
			self.push_back(next3);
			self.push_back_us(u_cnt);
			return crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider::BACKSLASH;
		}
		let next1: i32 = self.next_input_char();
		let digit1: i32 = crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider::digit(next1);
		if digit1 < 0 {
			self.push_back(next1);
			self.push_back(next2);
			self.push_back(next3);
			self.push_back_us(u_cnt);
			return crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider::BACKSLASH;
		}
		let next0: i32 = self.next_input_char();
		let digit0: i32 = crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider::digit(next0);
		if digit0 < 0 {
			self.push_back(next0);
			self.push_back(next1);
			self.push_back(next2);
			self.push_back(next3);
			self.push_back_us(u_cnt);
			return crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider::BACKSLASH;
		}
		let ch: i32 = digit3 << 12 | digit2 << 8 | digit1 << 4 | digit0;
		return self.clear_back_slash_seen(ch);
	}

	fn push_back_us(&mut self, cnt: i32) {
		for n in 0..cnt {
			self.push_back('u');
		}
	}

	fn digit(ch: i32) -> i32 {
		if ch >= '0' && ch <= '9' {
			return ch - '0';
		}
		if ch >= 'A' && ch <= 'F' {
			return 10 + ch - 'A';
		}
		if ch >= 'a' && ch <= 'f' {
			return 10 + ch - 'a';
		}
		return -1;
	}

	/// Processes column/line information from the input file.
	/// @return The next character or {@code -1} if no more input is available.
	fn next_input_char(&mut self) -> i32 {
		let result: i32 = self.next_buffered_char();
		return self._inputLine.process(result);
	}

	/// Retrieves the next un-escaped character from the buffered {@link #_input}.
	/// @return The next character or {@code -1} if no more input is available.
	fn next_buffered_char(&mut self) -> i32 {
		while self.is_buffer_empty() {
			let direct: i32 = self.fill_buffer();
			if direct < 0 {
				return crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider::EOF;
			}
		}
		return self._data[{ let _pos_ = self._pos; self._pos += 1; _pos_ }];
	}

	fn is_buffer_empty(&self) -> bool {
		return self._pos >= self._len;
	}

	fn fill_buffer(&mut self) -> i32 {
		self._pos = 0;
		let direct: i32 = self._input.read(self._data, 0, self._data.length);
		if direct != 0 {
			self._len = direct;
		}
		return direct;
	}

	fn push_back(&mut self, ch: i32) {
		if ch < 0 {
			return;
		}
		if self.is_buffer_empty() {
			self._pos = self._data.length;
			self._len = self._data.length;
		} else if self._pos == 0 {
			if self._len == self._data.length {
				// Buffer is completely full, no push possible, enlarge buffer.
				let new_data: [Option<char>; self._data.length + 1024] = [None; self._data.length + 1024];
				self._len = new_data.length;
				self._pos = new_data.length - self._data.length;
				System::arraycopy(self._data, 0, new_data, self._pos, self._data.length);
				self._data = new_data;
			} else {
				// Move contents to the right.
				let cnt: i32 = self._len - self._pos;
				self._pos = self._data.length - self._len;
				self._len = self._data.length;
				System::arraycopy(self._data, 0, self._data, self._pos, cnt);
			}
		}
		self._data[{ self._pos -= 1; self._pos }] = ch as char;
	}

	/// The {@link PositionMapping} being built during processing the file.
	pub fn get_position_mapping(&self) -> crate::com::github::javaparser::unicode_escape_processing_provider::PositionMapping {
		return self._mappingBuilder.get_mapping();
	}
}

impl crate::com::github::javaparser::provider::Provider for UnicodeEscapeProcessingProvider {}

impl java::io::Closeable for UnicodeEscapeProcessingProvider {}

impl java::lang::AutoCloseable for UnicodeEscapeProcessingProvider {}

/// An algorithm mapping {@link Position} form two corresponding files.
pub struct PositionMapping {
	_deltas: java::util::List,
}

impl PositionMapping {
	pub fn new() -> crate::com::github::javaparser::unicode_escape_processing_provider::PositionMapping {
		let mut self_ = PositionMapping {
			_deltas: null,
		};
		self_
	}

	/// Whether this is the identity transformation.
	pub fn is_empty(&self) -> bool {
		return self._deltas.isEmpty();
	}

	fn add(&self, line: i32, column: i32, line_delta: i32, column_delta: i32) {
		self._deltas.add(DeltaInfo::new(line, column, line_delta, column_delta));
	}

	/// Looks up the {@link PositionUpdate} for the given Position.
	pub fn lookup(&self, position: &crate::com::github::javaparser::position::Position) -> crate::com::github::javaparser::unicode_escape_processing_provider::PositionUpdate {
		let result: i32 = Collections::binarySearch(self._deltas, position);
		if result >= 0 {
			return self._deltas.get(result);
		}
		let insert_index: i32 = -result - 1;
		if insert_index == 0 {
			// Before the first delta info, identity mapping.
			return PositionUpdate.NONE;
		}
		return self._deltas.get(insert_index - 1);
	}

	/// Transforms the given {@link Position}.
	pub fn transform(&self, pos: &crate::com::github::javaparser::position::Position) -> crate::com::github::javaparser::position::Position {
		return self.lookup(pos).transform(pos);
	}

	/// Transforms the given {@link Range}.
	pub fn transform(&self, range: &crate::com::github::javaparser::range::Range) -> crate::com::github::javaparser::range::Range {
		let begin: Position = self.transform(range.begin);
		let end: Position = self.transform(range.end);
		if begin == range.begin && end == range.end {
			// No change.
			return range;
		}
		return Range::new(begin, end);
	}
}

/// Algorithm updating a {@link Position} from one file to a
/// {@link Position} in a corresponding file.
pub trait PositionUpdate {
	/// Maps the given line to an original line.
	fn transform_line(&self, line: i32) -> i32;

	/// Maps the given column to an original column.
	fn transform_column(&self, column: i32) -> i32;

	/// The transformed position.
	fn transform(&self, pos: &crate::com::github::javaparser::position::Position) -> crate::com::github::javaparser::position::Position {
		let line: i32 = pos.line;
		let column: i32 = pos.column;
		let transformed_line: i32 = self.transform_line(line);
		let transformed_column: i32 = self.transform_column(column);
		return Position::new(transformed_line, transformed_column);
	}
}

struct DeltaInfo {
	base: crate::com::github::javaparser::position::Position,
	_line_delta: i32,
	_column_delta: i32,
}

impl DeltaInfo {
	pub fn new(line: i32, column: i32, line_delta: i32, column_delta: i32) -> crate::com::github::javaparser::unicode_escape_processing_provider::DeltaInfo {
		let mut self_ = DeltaInfo {
			base: Position::new(line, column),
			_line_delta: 0,
			_column_delta: 0,
		};

		self_._lineDelta = line_delta;
		self_._columnDelta = column_delta;
		self_
	}

	pub fn transform_line(&self, source_line: i32) -> i32 {
		return source_line + self._lineDelta;
	}

	pub fn transform_column(&self, source_column: i32) -> i32 {
		return source_column + self._columnDelta;
	}

	pub fn to_string(&self) -> java::lang::String {
		return "(" + self.base.line + ", " + self.base.column + ": " + self._lineDelta + ", " + self._columnDelta + ")";
	}
}

impl crate::com::github::javaparser::unicode_escape_processing_provider::PositionUpdate for DeltaInfo {}

impl java::lang::Comparable for DeltaInfo {}

struct PositionMappingBuilder {
	_left: crate::com::github::javaparser::unicode_escape_processing_provider::LineCounter,
	_right: crate::com::github::javaparser::unicode_escape_processing_provider::LineCounter,
	_mapping: crate::com::github::javaparser::unicode_escape_processing_provider::PositionMapping,
	_line_delta: i32,
	_column_delta: i32,
}

impl PositionMappingBuilder {
	pub fn new(left: &crate::com::github::javaparser::unicode_escape_processing_provider::LineCounter, right: &crate::com::github::javaparser::unicode_escape_processing_provider::LineCounter) -> crate::com::github::javaparser::unicode_escape_processing_provider::PositionMappingBuilder {
		let mut self_ = PositionMappingBuilder {
			_left: null,
			_right: null,
			_mapping: null,
			_line_delta: 0,
			_column_delta: 0,
		};

		self_._left = left;
		self_._right = right;
		self_.update();
		self_
	}

	/// The built {@link PositionMapping}.
	pub fn get_mapping(&self) -> crate::com::github::javaparser::unicode_escape_processing_provider::PositionMapping {
		return self._mapping;
	}

	pub fn update(&mut self) {
		let line_delta: i32 = self._right.get_line() - self._left.get_line();
		let column_delta: i32 = self._right.get_column() - self._left.get_column();
		if line_delta != self._lineDelta || column_delta != self._columnDelta {
			self._mapping.add(&self._left.get_line(), &self._left.get_column(), line_delta, column_delta);
			self._lineDelta = line_delta;
			self._columnDelta = column_delta;
		}
	}
}

/// Processor keeping track of the current line and column in a stream of
/// incoming characters.
/// @see #process(int)
pub struct LineCounter {
	_cr_seen: bool,
	_line: i32,
	_column: i32,
}

impl LineCounter {
	pub fn new() -> crate::com::github::javaparser::unicode_escape_processing_provider::LineCounter {
		let mut self_ = LineCounter {
			_cr_seen: false,
			_line: 1,
			_column: 1,
		};
		self_
	}

	/// The line of the currently processed input character.
	pub fn get_line(&self) -> i32 {
		return self._line;
	}

	/// The column of the currently processed input character.
	pub fn get_column(&self) -> i32 {
		return self._column;
	}

	/// The current position.
	pub fn get_position(&self) -> crate::com::github::javaparser::position::Position {
		return Position::new(&self.get_line(), &self.get_column());
	}

	/// Analyzes the given character for line feed.
	pub fn process(&mut self, ch: i32) -> i32 {
		match ch {
			crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider::EOF => {
			},
			crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider::CR => {
				self.inc_line();
				self._crSeen = true;
			},
			crate::com::github::javaparser::unicode_escape_processing_provider::UnicodeEscapeProcessingProvider::LF => {
				// CR LF does only count as a single line terminator.
				if self._crSeen {
					self._crSeen = false;
				} else {
					self.inc_line();
				}
			},
			_ => {
				self._crSeen = false;
				self._column += 1;
			}
		}
		return ch;
	}

	fn inc_line(&mut self) {
		self._line += 1;
		self._column = 1;
	}
}