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

/// Token Manager Error.
pub struct TokenMgrException {
	base: java::lang::RuntimeException,
	error_code: i32,
}

impl TokenMgrException {
	const serialVersionUID: i64 = 1;

	pub const LEXICAL_ERROR: i32 = 0;

	pub const STATIC_LEXER_ERROR: i32 = 1;

	pub const INVALID_LEXICAL_STATE: i32 = 2;

	pub const LOOP_DETECTED: i32 = 3;

	/*
	   * Ordinals for various reasons why an Error of this type can be thrown.
	   */
	/// Replaces unprintable characters by their escaped (or unicode escaped)
	/// equivalents in the given string
	fn add_escapes(str: &java::lang::String) -> java::lang::String {
		let retval: StringBuilder = StringBuilder::new();
		for i in 0..str.length() {
			/* final */ let ch: char = str.charAt(i);
			match ch {
				'\b' => {
					retval.append("\\b");
					continue;
				},
				'\t' => {
					retval.append("\\t");
					continue;
				},
				'\n' => {
					retval.append("\\n");
					continue;
				},
				'\f' => {
					retval.append("\\f");
					continue;
				},
				'\r' => {
					retval.append("\\r");
					continue;
				},
				'\"' => {
					retval.append("\\\"");
					continue;
				},
				'\'' => {
					retval.append("\\\'");
					continue;
				},
				'\\' => {
					retval.append("\\\\");
					continue;
				},
				_ => {
					if ch < 0x20 || ch > 0x7e {
						let s: String = "0000" + Integer::toString(ch, 16);
						retval.append("\\u").append(&s.substring(s.length() - 4, &s.length()));
					} else {
						retval.append(ch);
					}
					continue;
				}
			}
		}
		return retval.toString();
	}

	/// Returns a detailed message for the Error when it is thrown by the
	/// token manager to indicate a lexical error.
	/// Parameters :
	/// EOFSeen     : indicates if EOF caused the lexical error
	/// curLexState : lexical state in which this error occurred
	/// errorLine   : line number when the error occurred
	/// errorColumn : column number when the error occurred
	/// errorAfter  : prefix that was seen before this error occurred
	/// curchar     : the offending character
	/// Note: You can customize the lexical error message by modifying this method.
	fn lexical_err(e_o_f_seen: bool, lex_state: i32, error_line: i32, error_column: i32, error_after: &java::lang::String, cur_char: i32) -> java::lang::String {
		let cur_char1: char = cur_char as char;
		return ("Lexical error at line " + error_line + ", column " + error_column + ".  Encountered: " + (if e_o_f_seen { "<EOF> " } else { ("\"" + crate::com::github::javaparser::token_mgr_exception::TokenMgrException::add_escapes(&String::valueOf(cur_char1)) + "\"") + " (" + cur_char + "), " }) + "after : \"" + crate::com::github::javaparser::token_mgr_exception::TokenMgrException::add_escapes(error_after) + "\"");
	}

	/// You can also modify the body of this method to customize your error messages.
	/// For example, cases like LOOP_DETECTED and INVALID_LEXICAL_STATE are not
	/// of end-users concern, so you can return something like :
	/// "Internal Error : Please file a bug report .... "
	/// from this method for such cases in the release version of your parser.
	pub fn get_message(&self) -> java::lang::String {
		return self.base.getMessage();
	}

	pub fn new() -> crate::com::github::javaparser::token_mgr_exception::TokenMgrException {
		let mut self_ = TokenMgrException {
			base: java::lang::RuntimeException::new(),
			error_code: 0,
		};
		self_
	}

	pub fn new(message: &java::lang::String, reason: i32) -> crate::com::github::javaparser::token_mgr_exception::TokenMgrException {
		let mut self_ = TokenMgrException {
			base: RuntimeException::new(message),
			error_code: 0,
		};

		self_.error_code = reason;
		self_
	}

	pub fn new(e_o_f_seen: bool, lex_state: i32, error_line: i32, error_column: i32, error_after: &java::lang::String, cur_char: i32, reason: i32) -> crate::com::github::javaparser::token_mgr_exception::TokenMgrException {
		let mut self_ = TokenMgrException::new(&crate::com::github::javaparser::token_mgr_exception::TokenMgrException::lexical_err(e_o_f_seen, lex_state, error_line, error_column, error_after, cur_char), reason);
		self_
	}
}

impl java::io::Serializable for TokenMgrException {}