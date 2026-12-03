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

use java::io::IOException;

pub struct StringProvider {
	m_s_str: java::lang::String,
	m_n_pos: i32,
	m_n_len: i32,
}

impl StringProvider {
	pub fn new(s_str: &java::lang::String) -> crate::com::github::javaparser::string_provider::StringProvider {
		let mut self_ = StringProvider {
			m_s_str: null,
			m_n_pos: 0,
			m_n_len: 0,
		};

		self_.m_s_str = s_str;
		self_.m_n_len = s_str.length();
		self_
	}

	pub fn read(&mut self, a_dest: &[u16], n_ofs: i32, n_len: i32) -> i32 {
		/* final */ let n_left: i32 = self.m_n_len - self.m_n_pos;
		if n_left <= 0 {
			return -1;
		}
		let mut n_chars_read: i32 = a_dest.length - n_ofs;
		if n_len < n_chars_read {
			n_chars_read = n_len;
		}
		if n_left < n_chars_read {
			n_chars_read = n_left;
		}
		self.m_s_str.getChars(self.m_n_pos, self.m_n_pos + n_chars_read, a_dest, n_ofs);
		self.m_n_pos += n_chars_read;
		return n_chars_read;
	}

	pub fn close(&mut self) {
		self.m_s_str = null;
	}
}

impl crate::com::github::javaparser::provider::Provider for StringProvider {}

impl java::io::Closeable for StringProvider {}

impl java::lang::AutoCloseable for StringProvider {}