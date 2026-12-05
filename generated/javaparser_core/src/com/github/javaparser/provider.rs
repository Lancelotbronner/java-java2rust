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

use crate::com::github::javaparser::*;
use java::io::IOException;

/// Abstract interface for reading from a stream.
/// The buffering should be done internally.
pub trait Provider: java::io::Closeable {
	/// Reads characters into an array
	/// @param aDest Destination buffer. May not be <code>null</code>.
	/// @param nOfs Offset at which to start storing characters. Must be &ge; 0.
	/// @param nLen The maximum possible number of characters to read. Must be &ge; 0.
	/// @return The number of characters read, or -1 at the end of the stream
	/// @exception IOException if reading fails
	fn read(&self, a_dest: &[u16], n_ofs: i32, n_len: i32) -> i32;
}