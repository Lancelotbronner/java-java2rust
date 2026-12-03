use crate::com::github::javaparser::utils::line_separator::LineSeparator;
use java::io::IOException;
use java::util::HashMap;
use java::util::Map;
use java::util::Optional;

/// {@link Provider} un-escaping unicode escape sequences in the input sequence.
pub struct LineEndingProcessingProvider {
	_input: crate::com::github::javaparser::provider::Provider,
	_data: &[u16],
	_len: i32,
	_pos: i32,
	eol_counts: java::util::Map,
}

impl LineEndingProcessingProvider {
	const EOF: i32 = -1;

	const DEFAULT_BUFFER_SIZE: i32 = 2048;

	pub fn new(input: &crate::com::github::javaparser::provider::Provider) -> crate::com::github::javaparser::line_ending_processing_provider::LineEndingProcessingProvider {
		let mut self_ = LineEndingProcessingProvider::new(crate::com::github::javaparser::line_ending_processing_provider::LineEndingProcessingProvider::DEFAULT_BUFFER_SIZE, input);
		self_
	}

	pub fn new(buffer_size: i32, input: &crate::com::github::javaparser::provider::Provider) -> crate::com::github::javaparser::line_ending_processing_provider::LineEndingProcessingProvider {
		let mut self_ = LineEndingProcessingProvider {
			_input: null,
			_data: null,
			_len: 0,
			_pos: 0,
			eol_counts: null,
		};

		self_._input = input;
		self_._data = &[None; buffer_size];
		self_
	}

	pub fn close(&self) /* thrown(java.io.IOException) */ {
		self._input.close();
	}

	fn fill_buffer(&mut self) -> i32 {
		self._pos = 0;
		let direct: i32 = self._input.read(self._data, 0, self._data.length);
		if direct != 0 {
			self._len = direct;
		}
		return direct;
	}

	pub fn get_detected_line_ending(&self) -> crate::com::github::javaparser::utils::line_separator::LineSeparator {
		return LineSeparator::get_line_ending(&self.eol_counts.getOrDefault(crate::com::github::javaparser::utils::line_separator::LineSeparator::Cr, 0), &self.eol_counts.getOrDefault(crate::com::github::javaparser::utils::line_separator::LineSeparator::Lf, 0), &self.eol_counts.getOrDefault(crate::com::github::javaparser::utils::line_separator::LineSeparator::Crlf, 0));
	}

	fn is_buffer_empty(&self) -> bool {
		return self._pos >= self._len;
	}

	/// Retrieves the next un-escaped character from the buffered {@link #_input}.
	/// @return The next character or {@code -1} if no more input is available.
	fn next_buffered_char(&mut self) -> i32 {
		while self.is_buffer_empty() {
			let direct: i32 = self.fill_buffer()?;
			if direct < 0 {
				return crate::com::github::javaparser::line_ending_processing_provider::LineEndingProcessingProvider::EOF;
			}
		}
		return self._data[{ let _pos_ = self._pos; self._pos += 1; _pos_ }];
	}

	pub fn read(&mut self, buffer: &[u16], offset: i32, len: i32) -> i32 {
		let mut pos: i32 = offset;
		let stop: i32 = offset + len;
		let mut previous_line_separator: LineSeparator = null;
		while pos < stop {
			let ch: i32 = self.next_buffered_char()?;
			if ch < 0 {
				if pos == offset {
					// Nothing read yet, this is the end of the stream.
					return crate::com::github::javaparser::line_ending_processing_provider::LineEndingProcessingProvider::EOF;
				}
				break;
			}
			let str: String = String::valueOf(ch as char);
			let lookup: Optional = LineSeparator::lookup(str);
			if lookup.isPresent() {
				let line_separator: LineSeparator = lookup.get();
				// Track the number of times this character is found..
				self.eol_counts.putIfAbsent(line_separator, 0);
				self.eol_counts.put(line_separator, self.eol_counts.get(line_separator) + 1);
				// line separator
				if line_separator == crate::com::github::javaparser::utils::line_separator::LineSeparator::Lf {
					if previous_line_separator == crate::com::github::javaparser::utils::line_separator::LineSeparator::Cr {
						self.eol_counts.putIfAbsent(crate::com::github::javaparser::utils::line_separator::LineSeparator::Crlf, 0);
						self.eol_counts.put(crate::com::github::javaparser::utils::line_separator::LineSeparator::Crlf, self.eol_counts.get(crate::com::github::javaparser::utils::line_separator::LineSeparator::Crlf) + 1);
					}
				}
				// If "this" (current) char <strong>is</strong> a line separator, set the next loop's "previous" to this
				previous_line_separator = line_separator;
			} else {
				// If "this" (current) char <strong>is not</strong> a line separator, set the next loop's "previous" to
				// null
				previous_line_separator = null;
			}
			buffer[{ let pos_ = pos; pos += 1; pos_ }] = ch as char;
		}
		return pos - offset;
	}
}

impl crate::com::github::javaparser::provider::Provider for LineEndingProcessingProvider {}

impl java::io::Closeable for LineEndingProcessingProvider {}

impl java::lang::AutoCloseable for LineEndingProcessingProvider {}