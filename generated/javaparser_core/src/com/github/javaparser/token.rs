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

pub trait Token {
	/// An optional attribute value of the Token.
	/// Tokens which are not used as syntactic sugar will often contain
	/// meaningful values that will be used later on by the compiler or
	/// interpreter. This attribute value is often different from the image.
	/// Any subclass of Token that actually wants to return a non-null value can
	/// override this method as appropriate.
	fn get_value(&self) -> java::lang::Object;
	/// Returns the image.
	fn to_string(&self) -> java::lang::String;
}

pub struct Token {
	base: TokenBase,
	kind: i32,
	begin_line: i32,
	begin_column: i32,
	end_line: i32,
	end_column: i32,
	image: java::lang::String,
	next: crate::com::github::javaparser::token::Token,
	special_token: crate::com::github::javaparser::token::Token,
}

impl crate::com::github::javaparser::token::Token for Token {
	/// An optional attribute value of the Token.
	/// Tokens which are not used as syntactic sugar will often contain
	/// meaningful values that will be used later on by the compiler or
	/// interpreter. This attribute value is often different from the image.
	/// Any subclass of Token that actually wants to return a non-null value can
	/// override this method as appropriate.
	fn get_value(&self) -> java::lang::Object { null }
	/// Returns the image.
	fn to_string(&self) -> java::lang::String { self.image }
}

impl Token {
	const serialVersionUID: i64 = 1;

	pub fn new() -> crate::com::github::javaparser::token::Token {
		let mut self_ = Token {
			base: TokenBase::new(),
			kind: 0,
			begin_line: 0,
			begin_column: 0,
			end_line: 0,
			end_column: 0,
			image: null,
			next: null,
			special_token: null,
		};
		self_
	}

	pub fn new(n_kind: i32) -> crate::com::github::javaparser::token::Token {
		let mut self_ = Token::new(n_kind, null);
		self_
	}

	pub fn new(n_kind: i32, s_image: &java::lang::String) -> crate::com::github::javaparser::token::Token {
		let mut self_ = Token {
			base: TokenBase::new(),
			kind: 0,
			begin_line: 0,
			begin_column: 0,
			end_line: 0,
			end_column: 0,
			image: null,
			next: null,
			special_token: null,
		};

		self_.kind = n_kind;
		self_.image = s_image;
		self_
	}

	/// Returns a new Token object, by default. However, if you want, you
	/// can create and return subclass objects based on the value of ofKind.
	/// Simply add the cases to the switch for all those special cases.
	/// For example, if you have a subclass of Token called IDToken that
	/// you want to create if ofKind is ID, simply add something like :
	/// case MyParserConstants.ID : return new IDToken(ofKind, image);
	/// to the following switch statement. Then you can cast matchedToken
	/// variable to the appropriate type and use sit in your lexical actions.
	pub fn new_token(of_kind: i32, image: &java::lang::String) -> crate::com::github::javaparser::token::Token {
		match of_kind {
			_ => Token::new(of_kind, image),
		}
	}

	pub fn new_token(of_kind: i32) -> crate::com::github::javaparser::token::Token {
		return crate::com::github::javaparser::token::Token::new_token(of_kind, null);
	}
}

impl java::io::Serializable for Token {}