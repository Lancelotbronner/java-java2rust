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

use java::io::BufferedReader;
use java::io::IOException;
use java::io::InputStream;
use java::io::InputStreamReader;
use java::io::Reader;

/// NOTE : This generated class can be safely deleted if installing in a GWT installation (use StringProvider instead)
pub struct StreamProvider {
	m_a_reader: java::io::Reader,
}

impl StreamProvider {
	pub fn new(stream: &java::io::InputStream, charset_name: &java::lang::String) /* thrown(java.io.IOException) */ -> crate::com::github::javaparser::stream_provider::StreamProvider {
		let mut self_ = StreamProvider::new(BufferedReader::new(InputStreamReader::new(stream, charset_name)));
		self_
	}

	pub fn new(stream: &java::io::InputStream, charset: &java::nio::charset::Charset) -> crate::com::github::javaparser::stream_provider::StreamProvider {
		let mut self_ = StreamProvider::new(BufferedReader::new(InputStreamReader::new(stream, charset)));
		self_
	}

	pub fn new(reader: &java::io::Reader) -> crate::com::github::javaparser::stream_provider::StreamProvider {
		let mut self_ = StreamProvider {
			m_a_reader: null,
		};

		self_.m_a_reader = reader;
		self_
	}

	pub fn read(&self, a_dest: &[u16], n_ofs: i32, n_len: i32) -> i32 {
		let mut result: i32 = self.m_a_reader.read(a_dest, n_ofs, n_len);
		/*  CBA -- Added 2014/03/29 -- 
	       This logic allows the generated Java code to be easily translated to C# (via sharpen) -
	       as in C# 0 represents end of file, and in Java, -1 represents end of file
	       See : http://msdn.microsoft.com/en-us/library/9kstw824(v=vs.110).aspx
	       ** Technically, this is not required for java but the overhead is extremely low compared to the code generation benefits.
		   */ 
		if result == 0 {
			if n_ofs < a_dest.length && n_len > 0 {
				result = -1;
			}
		}
		return result;
	}

	pub fn close(&self) /* thrown(java.io.IOException) */ {
		if self.m_a_reader != null {
			self.m_a_reader.close();
		}
	}
}

impl crate::com::github::javaparser::provider::Provider for StreamProvider {}

impl java::io::Closeable for StreamProvider {}

impl java::lang::AutoCloseable for StreamProvider {}