/*
 * Copyright (C) 2007-2010 Júlio Vilmar Gesser.
 * Copyright (C) 2011, 2013-2026 The JavaParser Team.
 *
 * This file is part of JavaParser.
 *
 * JavaParser can be used either under the terms of
 * a) the GNU Lesser General Public License as published by
 *     the Free Software Foundation, either version 3 of the License, or
 *     (at your option) any later version.
 * b) the terms of the Apache License
 *
 * You should have received a copy of both licenses in LICENCE.LGPL and
 * LICENCE.APACHE. Please refer to those files for details.
 *
 * JavaParser is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU Lesser General Public License for more details.
 */

/// An implementation of interface CharStream, where the stream is assumed to
/// contain only ASCII characters (without unicode processing).
pub trait SimpleCharStream: crate::com::github::javaparser::abstract_char_stream::AbstractCharStream {}

pub struct SimpleCharStream {
	base: crate::com::github::javaparser::abstract_char_stream::AbstractCharStream,
	input_stream: crate::com::github::javaparser::provider::Provider,
}

impl crate::com::github::javaparser::abstract_char_stream::AbstractCharStream for SimpleCharStream {
	/// Reinitialise.
	fn re_init(&mut self, dstream: &crate::com::github::javaparser::provider::Provider, startline: i32, startcolumn: i32, buffersize: i32) {
		self.input_stream = dstream;
		self.base.re_init(startline, startcolumn, buffersize);
	}
	fn stream_read(&self, a_buf: &[u16], n_ofs: i32, n_len: i32) -> i32 { self.input_stream.read(a_buf, n_ofs, n_len)? }
	fn stream_close(&self) /* thrown(java.io.IOException) */ { self.input_stream.close() }
	// Override this method if you need more aggressive buffer size expansion
	fn get_buf_size_after_expansion(&self) -> i32 { self.base.bufsize * 2 }
	fn expand_buff(&mut self, b_wrap_around: bool) {
		// Get the new buffer size
		/* final */ let n_new_buf_size: i32 = self.get_buf_size_after_expansion();
		/* final */ let newbuffer: [Option<char>; n_new_buf_size] = [None; n_new_buf_size];
		/* final */ let newbufline: [i32; n_new_buf_size] = [0; n_new_buf_size];
		/* final */ let newbufcolumn: [i32; n_new_buf_size] = [0; n_new_buf_size];
		// Number of chars to be preserved
		/* final */ let n_preserved_chars: i32 = self.base.bufsize - self.base.token_begin;
		if b_wrap_around {
			// Move from offset "tokenBegin" to offset 0
			// arraycopy(src, srcPos, dest, destPos, length)
			// copy the "tail end" to the "start" (index 0) of the new buffer array 
			System::arraycopy(self.base.buffer, self.base.token_begin, newbuffer, 0, n_preserved_chars);
			// copy the remaining "wrap around" content of the buffer from the start of the original buffer (starting at srcPos index 0) 
			System::arraycopy(self.base.buffer, 0, newbuffer, n_preserved_chars, self.base.bufpos);
			// swap the new buffer in place of the old buffer
			self.base.buffer = newbuffer;
			System::arraycopy(self.base.m_a_buf_line, self.base.token_begin, newbufline, 0, n_preserved_chars);
			System::arraycopy(self.base.m_a_buf_line, 0, newbufline, n_preserved_chars, self.base.bufpos);
			self.base.m_a_buf_line = newbufline;
			System::arraycopy(self.base.m_a_buf_column, self.base.token_begin, newbufcolumn, 0, n_preserved_chars);
			System::arraycopy(self.base.m_a_buf_column, 0, newbufcolumn, n_preserved_chars, self.base.bufpos);
			self.base.m_a_buf_column = newbufcolumn;
			self.base.bufpos += n_preserved_chars;
			self.base.max_next_char_ind = self.base.bufpos;
		} else {
			// Move from offset "tokenBegin" to offset 0
			System::arraycopy(self.base.buffer, self.base.token_begin, newbuffer, 0, n_preserved_chars);
			self.base.buffer = newbuffer;
			System::arraycopy(self.base.m_a_buf_line, self.base.token_begin, newbufline, 0, n_preserved_chars);
			self.base.m_a_buf_line = newbufline;
			System::arraycopy(self.base.m_a_buf_column, self.base.token_begin, newbufcolumn, 0, n_preserved_chars);
			self.base.m_a_buf_column = newbufcolumn;
			self.base.bufpos -= self.base.token_begin;
			self.base.max_next_char_ind = self.base.bufpos;
		}
		// Increase buffer size
		self.base.bufsize = n_new_buf_size;
		self.base.available = n_new_buf_size;
		self.base.token_begin = 0;
	}
	fn internal_adjust_buff_size(&mut self) {
		/* final */ let n_half_buffer_size: i32 = self.base.bufsize / 2;
		if self.base.available == self.base.bufsize {
			if self.base.token_begin < 0 {
				// If this method is called from "beginToken()"
				// Just refill the buffer from the start
				self.base.bufpos = 0;
				self.base.max_next_char_ind = 0;
			} else if self.base.token_begin > n_half_buffer_size {
				// The token started in the second half - fill the front part 
				self.base.bufpos = 0;
				self.base.max_next_char_ind = 0;
				// Available bytes are > 50%
				self.base.available = self.base.token_begin;
			} else {
				// Token starts in the first half
				// just append to existing buffer
				self.expand_buff(false);
			}
		} else {
			// A token was read across array boundaries 
			if self.base.available > self.base.token_begin {
				self.base.available = self.base.bufsize;
			} else if (self.base.token_begin - self.base.available) < n_half_buffer_size {
				self.expand_buff(true);
			} else {
				self.base.available = self.base.token_begin;
			}
		}
	}
	fn fill_buff(&mut self) /* thrown(java.io.IOException | java.lang.IllegalStateException) */ {
		if self.base.max_next_char_ind == self.base.available {
			self.internal_adjust_buff_size();
		}
		let r0 = 'try0: {
			// Read from underlying stream
			/* final */ let n_chars_read: i32 = match self.stream_read(self.base.buffer, self.base.max_next_char_ind, self.base.available - self.base.max_next_char_ind) {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			};
			if n_chars_read == -1 {
				// We reached the end of the file
				if let Err(e) = self.stream_close() {
					return Err(e);
				};
				// Caught down below and re-thrown
				break 'try0 Err(IOException::new("PGCC end of stream"));
			}
			self.base.max_next_char_ind += n_chars_read;
			break 'try0 Ok(());
		};
		match r0 {
			Err(ex) if java::lang::instance_of::<IOException>(ex) => {
				self.base.bufpos -= 1;
				// ?What is the reason of this? Backup of 0 does nothing
				self.backup(0)?;
				if self.base.token_begin == -1 {
					// Error occurred in "beginToken()"
					self.base.token_begin = self.base.bufpos;
				}
				return Err(ex);
			},
			Err(_) => (),
			Ok(_) => (),
		}
	}
	fn internal_set_buf_line_column(&mut self, n_line: i32, n_column: i32) {
		self.base.m_a_buf_line[self.base.bufpos] = n_line;
		self.base.m_a_buf_column[self.base.bufpos] = n_column;
	}
	fn internal_update_line_column(&mut self, c: u16) {
		self.base.m_n_column_no += 1;
		if self.base.m_b_prev_char_is_l_f {
			// It's a "\r\n" or "\n"
			// Start of a new line
			self.base.m_b_prev_char_is_l_f = false;
			self.base.m_n_column_no = 1;
			self.base.m_n_line_no += 1;
		} else if self.base.m_b_prev_char_is_c_r {
			self.base.m_b_prev_char_is_c_r = false;
			if c == '\n' {
				// It's a "\r\n"
				self.base.m_b_prev_char_is_l_f = true;
			} else {
				// It's only a "\r"
				self.base.m_n_column_no = 1;
				self.base.m_n_line_no += 1;
			}
		}
		match c {
			'\r' => {
				self.base.m_b_prev_char_is_c_r = true;
			},
			'\n' => {
				self.base.m_b_prev_char_is_l_f = true;
			},
			'\t' => {
				self.base.m_n_column_no -= 1;
				self.base.m_n_column_no += (self.base.m_n_tab_size - (self.base.m_n_column_no % self.base.m_n_tab_size));
			}
		}
		self.internal_set_buf_line_column(self.base.m_n_line_no, self.base.m_n_column_no);
	}
	fn read_char(&mut self) -> u16 {
		if self.base.in_buf > 0 {
			// Something is left from last backup
			self.base.in_buf -= 1;
			self.base.bufpos += 1;
			if self.base.bufpos == self.base.bufsize {
				// Buffer overflow
				self.base.bufpos = 0;
			}
			return self.base.buffer[self.base.bufpos];
		}
		self.base.bufpos += 1;
		if self.base.bufpos >= self.base.max_next_char_ind {
			self.fill_buff()?;
		}
		/* final */ let c: char = self.base.buffer[self.base.bufpos];
		if self.base.m_b_track_line_column {
			self.internal_update_line_column(c);
		}
		return c;
	}
	fn begin_token(&mut self) -> u16 {
		self.base.token_begin = -1;
		/* final */ let c: char = self.read_char()?;
		self.base.token_begin = self.base.bufpos;
		return c;
	}
	fn get_begin_column(&self) -> i32 { self.base.m_a_buf_column[self.base.token_begin] }
	fn get_begin_line(&self) -> i32 { self.base.m_a_buf_line[self.base.token_begin] }
	fn get_end_column(&self) -> i32 { self.base.m_a_buf_column[self.base.bufpos] }
	fn get_end_line(&self) -> i32 { self.base.m_a_buf_line[self.base.bufpos] }
	fn backup(&mut self, n_amount: i32) /* thrown(java.lang.IllegalStateException) */ {
		if n_amount > self.base.bufsize {
			return Err(IllegalStateException::new("Cannot back " + n_amount + " chars which is larger than the internal buffer size (" + self.base.bufsize + ")"));
		}
		self.base.in_buf += n_amount;
		self.base.bufpos -= n_amount;
		if self.base.bufpos < 0 {
			// Buffer underflow (modulo)
			self.base.bufpos += self.base.bufsize;
		}
	}
	fn get_image(&self) -> java::lang::String {
		if self.base.bufpos >= self.base.token_begin {
			// from tokenBegin to bufpos
			return String::new(self.base.buffer, self.base.token_begin, self.base.bufpos - self.base.token_begin + 1);
		}
		// from tokenBegin to bufsize, and from 0 to bufpos
		return String::new(self.base.buffer, self.base.token_begin, self.base.bufsize - self.base.token_begin) + String::new(self.base.buffer, 0, self.base.bufpos + 1);
	}
	fn get_suffix(&self, len: i32) -> &[u16] {
		let ret: [Option<char>; len] = [None; len];
		if (self.base.bufpos + 1) >= len {
			// one piece
			System::arraycopy(self.base.buffer, self.base.bufpos - len + 1, ret, 0, len);
		} else {
			// Wrap around
			/* final */ let n_part1: i32 = len - self.base.bufpos - 1;
			System::arraycopy(self.base.buffer, self.base.bufsize - n_part1, ret, 0, n_part1);
			System::arraycopy(self.base.buffer, 0, ret, n_part1, self.base.bufpos + 1);
		}
		return ret;
	}
	fn done(&mut self) {
		self.base.buffer = null;
		self.base.m_a_buf_line = null;
		self.base.m_a_buf_column = null;
	}
	fn get_tab_size(&self) -> i32 { self.base.m_n_tab_size }
	fn set_tab_size(&mut self, n_tab_size: i32) { self.base.m_n_tab_size = n_tab_size }
	/// Method to adjust line and column numbers for the start of a token.
	/// This is used internally to
	fn adjust_begin_line_column(&mut self, n_new_line: i32, new_col: i32) {
		let mut start: i32 = self.base.token_begin;
		let mut new_line: i32 = n_new_line;
		let mut len: i32;
		if self.base.bufpos >= self.base.token_begin {
			len = self.base.bufpos - self.base.token_begin + self.base.in_buf + 1;
		} else {
			len = self.base.bufsize - self.base.token_begin + self.base.bufpos + 1 + self.base.in_buf;
		}
		let mut i: i32 = 0;
		let mut j: i32 = 0;
		let mut k: i32 = 0;
		let mut next_col_diff: i32 = 0;
		let mut column_diff: i32 = 0;
		// TODO disassemble meaning and split up
		while i < len && self.base.m_a_buf_line[j = start % self.base.bufsize] == self.base.m_a_buf_line[k = { start += 1; start } % self.base.bufsize] {
			self.base.m_a_buf_line[j] = new_line;
			next_col_diff = column_diff + self.base.m_a_buf_column[k] - self.base.m_a_buf_column[j];
			self.base.m_a_buf_column[j] = new_col + column_diff;
			column_diff = next_col_diff;
			i += 1;
		}
		if i < len {
			self.base.m_a_buf_line[j] = { let new_line_ = new_line; new_line += 1; new_line_ };
			self.base.m_a_buf_column[j] = new_col + column_diff;
			while { let i_ = i; i += 1; i_ } < len {
				// TODO disassemble meaning and split up
				if self.base.m_a_buf_line[j = start % self.base.bufsize] != self.base.m_a_buf_line[{ start += 1; start } % self.base.bufsize] {
					self.base.m_a_buf_line[j] = { let new_line_ = new_line; new_line += 1; new_line_ };
				}else {self.base.m_a_buf_line[j] = new_line;
				}
			}
		}
		self.base.m_n_line_no = self.base.m_a_buf_line[j];
		self.base.m_n_column_no = self.base.m_a_buf_column[j];
	}
	/// @return the current line number. 0-based.
	fn get_line(&self) -> i32 { self.base.m_n_line_no }
	/// @return the current column number. 0-based.
	fn get_column(&self) -> i32 { self.base.m_n_column_no }
	fn is_track_line_column(&self) -> bool { self.base.m_b_track_line_column }
	fn set_track_line_column(&mut self, b_track_line_column: bool) { self.base.m_b_track_line_column = b_track_line_column }
}

impl crate::com::github::javaparser::simple_char_stream::SimpleCharStream for SimpleCharStream {

}

impl SimpleCharStream {
	pub fn new(dstream: &crate::com::github::javaparser::provider::Provider, startline: i32, startcolumn: i32, buffersize: i32) -> crate::com::github::javaparser::simple_char_stream::SimpleCharStream {
		let mut self_ = SimpleCharStream {
			base: AbstractCharStream::new(startline, startcolumn, buffersize),
			input_stream: null,
		};

		self_.input_stream = dstream;
		self_
	}

	pub fn new(dstream: &crate::com::github::javaparser::provider::Provider, startline: i32, startcolumn: i32) -> crate::com::github::javaparser::simple_char_stream::SimpleCharStream {
		let mut self_ = SimpleCharStream::new(dstream, startline, startcolumn, crate::com::github::javaparser::abstract_char_stream::AbstractCharStream::DEFAULT_BUF_SIZE);
		self_
	}

	pub fn new(dstream: &crate::com::github::javaparser::provider::Provider) -> crate::com::github::javaparser::simple_char_stream::SimpleCharStream {
		let mut self_ = SimpleCharStream::new(dstream, 1, 1, crate::com::github::javaparser::abstract_char_stream::AbstractCharStream::DEFAULT_BUF_SIZE);
		self_
	}
}

impl crate::com::github::javaparser::char_stream::CharStream for SimpleCharStream {}