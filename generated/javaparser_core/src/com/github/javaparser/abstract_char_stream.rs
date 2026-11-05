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

pub struct AbstractCharStream {
	m_n_tab_size: i32,
	buffer: &[u16],
	bufsize: i32,
	bufpos: i32,
	available: i32,
	token_begin: i32,
	in_buf: i32,
	max_next_char_ind: i32,
	m_a_buf_line: &[i32],
	m_a_buf_column: &[i32],
	m_n_line_no: i32,
	m_n_column_no: i32,
	m_b_prev_char_is_c_r: bool,
	m_b_prev_char_is_l_f: bool,
	m_b_track_line_column: bool,
}

impl AbstractCharStream {
	pub const DEFAULT_BUF_SIZE: i32 = 4096;

	fn hexval(c: u16) -> i32 {
		match c {
			'0' => 0,
			'1' => 1,
			'2' => 2,
			'3' => 3,
			'4' => 4,
			'5' => 5,
			'6' => 6,
			'7' => 7,
			'8' => 8,
			'9' => 9,
			'a' => {
			},
			'A' => 10,
			'b' => {
			},
			'B' => 11,
			'c' => {
			},
			'C' => 12,
			'd' => {
			},
			'D' => 13,
			'e' => {
			},
			'E' => 14,
			'f' => {
			},
			'F' => 15,
			_ => {
				return Err(IOException::new("Invalid hex char '" + c + "' (=" + c as i32 + ") provided!"));
			}
		}
	}

	pub fn new(n_start_line: i32, n_start_column: i32, n_buffer_size: i32) -> crate::com::github::javaparser::abstract_char_stream::AbstractCharStream {
		let mut self_ = AbstractCharStream {
			m_n_tab_size: 1,
			buffer: null,
			bufsize: 0,
			bufpos: 0,
			available: 0,
			token_begin: 0,
			in_buf: 0,
			max_next_char_ind: 0,
			m_a_buf_line: null,
			m_a_buf_column: null,
			m_n_line_no: 0,
			m_n_column_no: 0,
			m_b_prev_char_is_c_r: false,
			m_b_prev_char_is_l_f: false,
			m_b_track_line_column: true,
		};

		self_.re_init(n_start_line, n_start_column, n_buffer_size);
		self_
	}

	/// Reinitialise.
	pub fn re_init(&mut self, n_start_line: i32, n_start_column: i32, n_buffer_size: i32) {
		self.m_n_line_no = n_start_line;
		self.m_n_column_no = n_start_column - 1;
		self.m_b_prev_char_is_c_r = false;
		self.m_b_prev_char_is_l_f = false;
		if self.buffer == null || n_buffer_size != self.buffer.length {
			self.bufsize = n_buffer_size;
			self.available = n_buffer_size;
			self.buffer = &[None; n_buffer_size];
			self.m_a_buf_line = &[0; n_buffer_size];
			self.m_a_buf_column = &[0; n_buffer_size];
		}
		self.max_next_char_ind = 0;
		self.in_buf = 0;
		self.token_begin = 0;
		self.bufpos = -1;
	}

	/// Read from the underlying stream.
	/// @param aBuf the buffer to be filled
	/// @param nOfs The offset into the buffer. 0-based
	/// @param nLen Number of chars to read.
	/// @return Number of effective chars read, or -1 on error.
	fn stream_read(&self, a_buf: &[u16], n_ofs: i32, n_len: i32) -> i32 {}

	/// Close the underlying stream.
	/// @throws java.io.IOException If closing fails.
	fn stream_close(&self) /* thrown(java.io.IOException) */ {}

	// Override this method if you need more aggressive buffer size expansion
	fn get_buf_size_after_expansion(&self) -> i32 {
		// Double the size by default
		return self.bufsize * 2;
	}

	fn expand_buff(&mut self, b_wrap_around: bool) {
		// Get the new buffer size
		/* final */ let n_new_buf_size: i32 = self.get_buf_size_after_expansion();
		/* final */ let newbuffer: [Option<char>; n_new_buf_size] = [None; n_new_buf_size];
		/* final */ let newbufline: [i32; n_new_buf_size] = [0; n_new_buf_size];
		/* final */ let newbufcolumn: [i32; n_new_buf_size] = [0; n_new_buf_size];
		// Number of chars to be preserved
		/* final */ let n_preserved_chars: i32 = self.bufsize - self.token_begin;
		if b_wrap_around {
			// Move from offset "tokenBegin" to offset 0
			// arraycopy(src, srcPos, dest, destPos, length)
			// copy the "tail end" to the "start" (index 0) of the new buffer array 
			System::arraycopy(self.buffer, self.token_begin, newbuffer, 0, n_preserved_chars);
			// copy the remaining "wrap around" content of the buffer from the start of the original buffer (starting at srcPos index 0) 
			System::arraycopy(self.buffer, 0, newbuffer, n_preserved_chars, self.bufpos);
			// swap the new buffer in place of the old buffer
			self.buffer = newbuffer;
			System::arraycopy(self.m_a_buf_line, self.token_begin, newbufline, 0, n_preserved_chars);
			System::arraycopy(self.m_a_buf_line, 0, newbufline, n_preserved_chars, self.bufpos);
			self.m_a_buf_line = newbufline;
			System::arraycopy(self.m_a_buf_column, self.token_begin, newbufcolumn, 0, n_preserved_chars);
			System::arraycopy(self.m_a_buf_column, 0, newbufcolumn, n_preserved_chars, self.bufpos);
			self.m_a_buf_column = newbufcolumn;
			self.bufpos += n_preserved_chars;
			self.max_next_char_ind = self.bufpos;
		} else {
			// Move from offset "tokenBegin" to offset 0
			System::arraycopy(self.buffer, self.token_begin, newbuffer, 0, n_preserved_chars);
			self.buffer = newbuffer;
			System::arraycopy(self.m_a_buf_line, self.token_begin, newbufline, 0, n_preserved_chars);
			self.m_a_buf_line = newbufline;
			System::arraycopy(self.m_a_buf_column, self.token_begin, newbufcolumn, 0, n_preserved_chars);
			self.m_a_buf_column = newbufcolumn;
			self.bufpos -= self.token_begin;
			self.max_next_char_ind = self.bufpos;
		}
		// Increase buffer size
		self.bufsize = n_new_buf_size;
		self.available = n_new_buf_size;
		self.token_begin = 0;
	}

	fn internal_adjust_buff_size(&mut self) {
		/* final */ let n_half_buffer_size: i32 = self.bufsize / 2;
		if self.available == self.bufsize {
			if self.token_begin < 0 {
				// If this method is called from "beginToken()"
				// Just refill the buffer from the start
				self.bufpos = 0;
				self.max_next_char_ind = 0;
			} else if self.token_begin > n_half_buffer_size {
				// The token started in the second half - fill the front part 
				self.bufpos = 0;
				self.max_next_char_ind = 0;
				// Available bytes are > 50%
				self.available = self.token_begin;
			} else {
				// Token starts in the first half
				// just append to existing buffer
				self.expand_buff(false);
			}
		} else {
			// A token was read across array boundaries 
			if self.available > self.token_begin {
				self.available = self.bufsize;
			} else if (self.token_begin - self.available) < n_half_buffer_size {
				self.expand_buff(true);
			} else {
				self.available = self.token_begin;
			}
		}
	}

	fn fill_buff(&mut self) /* thrown(java.io.IOException | java.lang.IllegalStateException) */ {
		if self.max_next_char_ind == self.available {
			self.internal_adjust_buff_size();
		}
		let r0 = 'try0: {
			// Read from underlying stream
			/* final */ let n_chars_read: i32 = match self.stream_read(self.buffer, self.max_next_char_ind, self.available - self.max_next_char_ind) {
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
			self.max_next_char_ind += n_chars_read;
			break 'try0 Ok(());
		};
		match r0 {
			Err(ex) if java::lang::instance_of::<IOException>(ex) => {
				self.bufpos -= 1;
				// ?What is the reason of this? Backup of 0 does nothing
				self.backup(0)?;
				if self.token_begin == -1 {
					// Error occurred in "beginToken()"
					self.token_begin = self.bufpos;
				}
				return Err(ex);
			},
			Err(_) => (),
			Ok(_) => (),
		}
	}

	fn internal_set_buf_line_column(&mut self, n_line: i32, n_column: i32) {
		self.m_a_buf_line[self.bufpos] = n_line;
		self.m_a_buf_column[self.bufpos] = n_column;
	}

	fn internal_update_line_column(&mut self, c: u16) {
		self.m_n_column_no += 1;
		if self.m_b_prev_char_is_l_f {
			// It's a "\r\n" or "\n"
			// Start of a new line
			self.m_b_prev_char_is_l_f = false;
			self.m_n_column_no = 1;
			self.m_n_line_no += 1;
		} else if self.m_b_prev_char_is_c_r {
			self.m_b_prev_char_is_c_r = false;
			if c == '\n' {
				// It's a "\r\n"
				self.m_b_prev_char_is_l_f = true;
			} else {
				// It's only a "\r"
				self.m_n_column_no = 1;
				self.m_n_line_no += 1;
			}
		}
		match c {
			'\r' => {
				self.m_b_prev_char_is_c_r = true;
			},
			'\n' => {
				self.m_b_prev_char_is_l_f = true;
			},
			'\t' => {
				self.m_n_column_no -= 1;
				self.m_n_column_no += (self.m_n_tab_size - (self.m_n_column_no % self.m_n_tab_size));
			}
		}
		self.internal_set_buf_line_column(self.m_n_line_no, self.m_n_column_no);
	}

	pub fn read_char(&mut self) -> u16 {
		if self.in_buf > 0 {
			// Something is left from last backup
			self.in_buf -= 1;
			self.bufpos += 1;
			if self.bufpos == self.bufsize {
				// Buffer overflow
				self.bufpos = 0;
			}
			return self.buffer[self.bufpos];
		}
		self.bufpos += 1;
		if self.bufpos >= self.max_next_char_ind {
			self.fill_buff()?;
		}
		/* final */ let c: char = self.buffer[self.bufpos];
		if self.m_b_track_line_column {
			self.internal_update_line_column(c);
		}
		return c;
	}

	pub fn begin_token(&mut self) -> u16 {
		self.token_begin = -1;
		/* final */ let c: char = self.read_char()?;
		self.token_begin = self.bufpos;
		return c;
	}

	pub fn get_begin_column(&self) -> i32 {
		return self.m_a_buf_column[self.token_begin];
	}

	pub fn get_begin_line(&self) -> i32 {
		return self.m_a_buf_line[self.token_begin];
	}

	pub fn get_end_column(&self) -> i32 {
		return self.m_a_buf_column[self.bufpos];
	}

	pub fn get_end_line(&self) -> i32 {
		return self.m_a_buf_line[self.bufpos];
	}

	pub fn backup(&mut self, n_amount: i32) /* thrown(java.lang.IllegalStateException) */ {
		if n_amount > self.bufsize {
			return Err(IllegalStateException::new("Cannot back " + n_amount + " chars which is larger than the internal buffer size (" + self.bufsize + ")"));
		}
		self.in_buf += n_amount;
		self.bufpos -= n_amount;
		if self.bufpos < 0 {
			// Buffer underflow (modulo)
			self.bufpos += self.bufsize;
		}
	}

	pub fn get_image(&self) -> java::lang::String {
		if self.bufpos >= self.token_begin {
			// from tokenBegin to bufpos
			return String::new(self.buffer, self.token_begin, self.bufpos - self.token_begin + 1);
		}
		// from tokenBegin to bufsize, and from 0 to bufpos
		return String::new(self.buffer, self.token_begin, self.bufsize - self.token_begin) + String::new(self.buffer, 0, self.bufpos + 1);
	}

	pub fn get_suffix(&self, len: i32) -> &[u16] {
		let ret: [Option<char>; len] = [None; len];
		if (self.bufpos + 1) >= len {
			// one piece
			System::arraycopy(self.buffer, self.bufpos - len + 1, ret, 0, len);
		} else {
			// Wrap around
			/* final */ let n_part1: i32 = len - self.bufpos - 1;
			System::arraycopy(self.buffer, self.bufsize - n_part1, ret, 0, n_part1);
			System::arraycopy(self.buffer, 0, ret, n_part1, self.bufpos + 1);
		}
		return ret;
	}

	pub fn done(&mut self) {
		self.buffer = null;
		self.m_a_buf_line = null;
		self.m_a_buf_column = null;
	}

	pub fn get_tab_size(&self) -> i32 {
		return self.m_n_tab_size;
	}

	pub fn set_tab_size(&mut self, n_tab_size: i32) {
		self.m_n_tab_size = n_tab_size;
	}

	/// Method to adjust line and column numbers for the start of a token.
	/// This is used internally to
	pub fn adjust_begin_line_column(&mut self, n_new_line: i32, new_col: i32) {
		let mut start: i32 = self.token_begin;
		let mut new_line: i32 = n_new_line;
		let mut len: i32;
		if self.bufpos >= self.token_begin {
			len = self.bufpos - self.token_begin + self.in_buf + 1;
		} else {
			len = self.bufsize - self.token_begin + self.bufpos + 1 + self.in_buf;
		}
		let mut i: i32 = 0;
		let mut j: i32 = 0;
		let mut k: i32 = 0;
		let mut next_col_diff: i32 = 0;
		let mut column_diff: i32 = 0;
		// TODO disassemble meaning and split up
		while i < len && self.m_a_buf_line[j = start % self.bufsize] == self.m_a_buf_line[k = { start += 1; start } % self.bufsize] {
			self.m_a_buf_line[j] = new_line;
			next_col_diff = column_diff + self.m_a_buf_column[k] - self.m_a_buf_column[j];
			self.m_a_buf_column[j] = new_col + column_diff;
			column_diff = next_col_diff;
			i += 1;
		}
		if i < len {
			self.m_a_buf_line[j] = { let new_line_ = new_line; new_line += 1; new_line_ };
			self.m_a_buf_column[j] = new_col + column_diff;
			while { let i_ = i; i += 1; i_ } < len {
				// TODO disassemble meaning and split up
				if self.m_a_buf_line[j = start % self.bufsize] != self.m_a_buf_line[{ start += 1; start } % self.bufsize] {
					self.m_a_buf_line[j] = { let new_line_ = new_line; new_line += 1; new_line_ };
				}else {self.m_a_buf_line[j] = new_line;
				}
			}
		}
		self.m_n_line_no = self.m_a_buf_line[j];
		self.m_n_column_no = self.m_a_buf_column[j];
	}

	/// @return the current line number. 0-based.
	fn get_line(&self) -> i32 {
		return self.m_n_line_no;
	}

	/// @return the current column number. 0-based.
	fn get_column(&self) -> i32 {
		return self.m_n_column_no;
	}

	pub fn is_track_line_column(&self) -> bool {
		return self.m_b_track_line_column;
	}

	pub fn set_track_line_column(&mut self, b_track_line_column: bool) {
		self.m_b_track_line_column = b_track_line_column;
	}
}

impl crate::com::github::javaparser::char_stream::CharStream for AbstractCharStream {}