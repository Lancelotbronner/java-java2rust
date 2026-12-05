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
use java::lang::*;

pub trait CharStream {
	/// Get the next character from the selected input. The method
	/// of selecting the input is the responsibility of the class
	/// implementing this interface.
	/// @return the next character from the selected input
	/// @throws java.io.IOException on IO error
	fn read_char(&self) -> u16;

	/// @return the column number of the first character for current token (being
	/// matched after the last call to beginToken).
	fn get_begin_column(&self) -> i32;

	/// @return the line number of the first character for current token (being
	/// matched after the last call to BeginToken).
	fn get_begin_line(&self) -> i32;

	/// @return the column number of the last character for current token (being
	/// matched after the last call to BeginToken).
	fn get_end_column(&self) -> i32;

	/// @return the line number of the last character for current token (being
	/// matched after the last call to BeginToken).
	fn get_end_line(&self) -> i32;

	/// Backs up the input stream by amount steps. Lexer calls this method if it
	/// had already read some characters, but could not use them to match a
	/// (longer) token. So, they will be used again as the prefix of the next
	/// token and it is the implemetation's responsibility to do this right.
	/// @param amount Number of chars to back up.
	fn backup(&self, amount: i32);

	/// @return the next character that marks the beginning of the next token.
	/// All characters must remain in the buffer between two successive calls
	/// to this method to implement backup correctly.
	fn begin_token(&self) -> u16;

	/// @return a string made up of characters from the marked token beginning
	/// to the current buffer position. Implementations have the choice of returning
	/// anything that they want to. For example, for efficiency, one might decide
	/// to just return null, which is a valid implementation.
	fn get_image(&self) -> String;

	/// @return an array of characters that make up the suffix of length 'len' for
	/// the currently matched token. This is used to build up the matched string
	/// for use in actions in the case of MORE. A simple and inefficient
	/// implementation of this is as follows:
	/// <pre>
	/// {
	/// String t = getImage();
	/// return t.substring(t.length() - len, t.length()).toCharArray();
	/// }
	/// </pre>
	fn get_suffix(&self, len: i32) -> &[u16];

	/// The lexer calls this function to indicate that it is done with the stream
	/// and hence implementations can free any resources held by this class.
	/// Again, the body of this function can be just empty and it will not
	/// affect the lexer's operation.
	fn done(&self);

	// Getters and setters
	/// @return Current tab size.
	fn get_tab_size(&self) -> i32;

	/// Set the tab size to use.
	/// @param i spaces per tab
	fn set_tab_size(&self, i: i32);

	/// @return <code>true</code> if line number and column numbers should be tracked.
	fn is_track_line_column(&self) -> bool;

	/// Enable or disable line number and column number tracking.
	/// @param trackLineColumn <code>true</code> to track it, <code>false</code> to not do it.
	fn set_track_line_column(&self, track_line_column: bool);
}