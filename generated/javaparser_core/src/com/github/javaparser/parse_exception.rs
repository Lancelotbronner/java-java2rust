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

/// This exception is thrown when parse errors are encountered.
/// You can explicitly create objects of this exception type by
/// calling the method generateParseException in the generated
/// parser.
/// You can modify this class to customize your error reporting
/// mechanisms so long as you retain the public fields.
pub struct ParseException {
	base: java::lang::Exception,
	current_token: crate::com::github::javaparser::token::Token,
	expected_token_sequences: &[&[i32]],
	token_image: &[java::lang::String],
}

impl ParseException {
	const INDENT: java::lang::String = "    ";

	const EOL: java::lang::String = "\n";

	pub fn new(current_token_val: &crate::com::github::javaparser::token::Token, expected_token_sequences_val: &[&[i32]], token_image_val: &[java::lang::String]) -> crate::com::github::javaparser::parse_exception::ParseException {
		let mut self_ = ParseException::new(current_token_val, expected_token_sequences_val, token_image_val, null);
		self_
	}

	pub fn new(current_token_val: &crate::com::github::javaparser::token::Token, expected_token_sequences_val: &[&[i32]], token_image_val: &[java::lang::String], lexical_state_name: &java::lang::String) -> crate::com::github::javaparser::parse_exception::ParseException {
		let mut self_ = ParseException {
			base: Exception::new(&crate::com::github::javaparser::parse_exception::ParseException::_initialise(current_token_val, expected_token_sequences_val, token_image_val, lexical_state_name)),
			current_token: null,
			expected_token_sequences: null,
			token_image: null,
		};

		self_.current_token = current_token_val;
		self_.expected_token_sequences = expected_token_sequences_val;
		self_.token_image = token_image_val;
		self_
	}

	pub fn new() -> crate::com::github::javaparser::parse_exception::ParseException {
		let mut self_ = ParseException {
			base: Exception::new(),
			current_token: null,
			expected_token_sequences: null,
			token_image: null,
		};
		self_
	}

	pub fn new(message: &java::lang::String) -> crate::com::github::javaparser::parse_exception::ParseException {
		let mut self_ = ParseException {
			base: Exception::new(message),
			current_token: null,
			expected_token_sequences: null,
			token_image: null,
		};
		self_
	}

	/// The following constructors are for use by you for whatever
	/// purpose you can think of.  Constructing the exception in this
	/// manner makes the exception behave in the normal way - i.e., as
	/// documented in the class "Throwable".  The fields "errorToken",
	/// "expectedTokenSequences", and "tokenImage" do not contain
	/// relevant information.  The JavaCC generated code does not use
	/// these constructors.
	/// It uses "currentToken" and "expectedTokenSequences" to generate a parse
	/// error message and returns it.  If this object has been created
	/// due to a parse error, and you do not catch it (it gets thrown
	/// from the parser) the correct error message
	/// gets displayed.
	fn _initialise(current_token: &crate::com::github::javaparser::token::Token, expected_token_sequences: &[&[i32]], token_image: &[java::lang::String], lexical_state_name: &java::lang::String) -> java::lang::String {
		let expected: StringBuilder = StringBuilder::new();
		let mut max_size: i32 = 0;
		let sorted_options: TreeSet = TreeSet::new();
		for i in 0..expected_token_sequences.length {
			if max_size < expected_token_sequences[i].length {
				max_size = expected_token_sequences[i].length;
			}
			for j in 0..expected_token_sequences[i].length {
				sorted_options.add(token_image[expected_token_sequences[i][j]]);
			}
		}
		for option in sorted_options {
			expected.append(crate::com::github::javaparser::parse_exception::ParseException::INDENT).append(option).append(crate::com::github::javaparser::parse_exception::ParseException::EOL);
		}
		let sb: StringBuilder = StringBuilder::new();
		sb.append("Encountered unexpected token:");
		let mut tok: Token = current_token.next;
		for i in 0..max_size {
			let token_text: String = tok.image;
			let escaped_token_text: String = crate::com::github::javaparser::parse_exception::ParseException::add_escapes(token_text);
			if i != 0 {
				sb.append(' ');
			}
			if tok.kind == 0 {
				sb.append(token_image[0]);
				break;
			}
			sb.append(" \"");
			sb.append(escaped_token_text);
			sb.append("\"");
			sb.append(" " + token_image[tok.kind]);
			tok = tok.next;
		}
		sb.append(crate::com::github::javaparser::parse_exception::ParseException::EOL).append(crate::com::github::javaparser::parse_exception::ParseException::INDENT).append("at line ").append(current_token.next.beginLine).append(", column ").append(current_token.next.beginColumn);
		sb.append(".").append(crate::com::github::javaparser::parse_exception::ParseException::EOL);
		if expected_token_sequences.length == 0 {// Nothing to add here
		} else {
			sb.append(crate::com::github::javaparser::parse_exception::ParseException::EOL).append("Was expecting").append(if expected_token_sequences.length == 1 { ":" } else { " one of:" }).append(crate::com::github::javaparser::parse_exception::ParseException::EOL).append(crate::com::github::javaparser::parse_exception::ParseException::EOL).append(expected);
		}
		return sb.toString();
	}

	/// Used to convert raw characters to their escaped version
	/// when these raw version cannot be used as part of an ASCII
	/// string literal.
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
						retval.append("\\u" + s.substring(s.length() - 4, &s.length()));
					} else {
						retval.append(ch);
					}
					continue;
				}
			}
		}
		return retval.toString();
	}
}

impl java::io::Serializable for ParseException {}