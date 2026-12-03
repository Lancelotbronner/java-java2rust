use crate::com::github::javaparser::generated_java_parser_constants::GeneratedJavaParserConstants::*;
use crate::com::github::javaparser::utils::line_separator::LineSeparator;

/// Complements GeneratedJavaParserConstants
pub struct TokenTypes;

impl TokenTypes {
	pub fn is_whitespace(kind: i32) -> bool {
		return crate::com::github::javaparser::token_types::TokenTypes::get_category(kind)?.is_whitespace();
	}

	pub fn is_end_of_line_token(kind: i32) -> bool {
		return crate::com::github::javaparser::token_types::TokenTypes::get_category(kind)?.is_end_of_line();
	}

	pub fn is_whitespace_or_comment(kind: i32) -> bool {
		return crate::com::github::javaparser::token_types::TokenTypes::get_category(kind)?.is_whitespace_or_comment();
	}

	/// @deprecated Use {@link #isWhitespaceButNotEndOfLine(int)} which more explicitly reflects that this also includes
	/// other whitespace e.g. {@code EOF} and {@code CTRL_Z} and a large number of other characters.
	/// See the grammar for details of exactly which characters are included as a "space" (.
	/// <pre>{@code
	/// <SPACE: [" ", "\t", "\f", "\u0085", "\u00A0", "\u1680", "\u180e", "\u2000", "\u2001", "\u2002", "\u2003", "\u2004", "\u2005",
	/// "\u2006", "\u2007", "\u2008", "\u2009", "\u200a", "\u200b", "\u200c", "\u200d", "\u2028", "\u2029", "\u202f", "\u205f", "\u2060", "\u3000", "\ufeff"]>
	/// }</pre>
	pub fn is_space_or_tab(kind: i32) -> bool {
		return crate::com::github::javaparser::token_types::TokenTypes::is_whitespace_but_not_end_of_line(kind);
	}

	pub fn is_whitespace_but_not_end_of_line(kind: i32) -> bool {
		return crate::com::github::javaparser::token_types::TokenTypes::get_category(kind)?.is_whitespace_but_not_end_of_line();
	}

	pub fn is_comment(kind: i32) -> bool {
		return crate::com::github::javaparser::token_types::TokenTypes::get_category(kind)?.is_comment();
	}

	/// @return the kind of EOL token to use on the platform you're running on.
	pub fn eol_token_kind(line_separator: &crate::com::github::javaparser::utils::line_separator::LineSeparator) -> i32 {
		if line_separator.equals_string(crate::com::github::javaparser::utils::line_separator::LineSeparator::Lf) {
			return UNIX_EOL;
		}
		if line_separator.equals_string(crate::com::github::javaparser::utils::line_separator::LineSeparator::Crlf) {
			return WINDOWS_EOL;
		}
		if line_separator.equals_string(crate::com::github::javaparser::utils::line_separator::LineSeparator::Cr) {
			return OLD_MAC_EOL;
		}
		return Err(AssertionError::new("Unknown EOL character sequence"));
	}

	pub fn eol_token_kind() -> i32 {
		return crate::com::github::javaparser::token_types::TokenTypes::eol_token_kind(crate::com::github::javaparser::utils::line_separator::LineSeparator::System)?;
	}

	/// @return the token kind for a single space.
	pub fn space_token_kind() -> i32 {
		return SPACE;
	}

	/// Category of a token, a little more detailed than
	/// <a href="https://docs.oracle.com/javase/specs/jls/se8/html/jls-3.html#jls-3.5">The JLS</a>.
	pub fn get_category(kind: i32) -> crate::com::github::javaparser::java_token::Category {
		match kind {
			WINDOWS_EOL => {
			},
			UNIX_EOL => {
			},
			OLD_MAC_EOL => crate::com::github::javaparser::java_token::Category::Eol,
			EOF => {
			},
			SPACE => {
			},
			CTRL_Z => crate::com::github::javaparser::java_token::Category::WhitespaceNoEol,
			SINGLE_LINE_COMMENT => {
			},
			JAVADOC_COMMENT => {
			},
			MULTI_LINE_COMMENT => crate::com::github::javaparser::java_token::Category::Comment,
			ABSTRACT => {
			},
			ASSERT => {
			},
			BOOLEAN => {
			},
			BREAK => {
			},
			BYTE => {
			},
			CASE => {
			},
			CATCH => {
			},
			CHAR => {
			},
			CLASS => {
			},
			CONST => {
			},
			CONTINUE => {
			},
			_DEFAULT => {
			},
			DO => {
			},
			DOUBLE => {
			},
			ELSE => {
			},
			ENUM => {
			},
			EXTENDS => {
			},
			FINAL => {
			},
			FINALLY => {
			},
			FLOAT => {
			},
			FOR => {
			},
			GOTO => {
			},
			IF => {
			},
			IMPLEMENTS => {
			},
			IMPORT => {
			},
			INSTANCEOF => {
			},
			INT => {
			},
			INTERFACE => {
			},
			LONG => {
			},
			NATIVE => {
			},
			NEW => {
			},
			PACKAGE => {
			},
			PRIVATE => {
			},
			PROTECTED => {
			},
			PUBLIC => {
			},
			RECORD => {
			},
			RETURN => {
			},
			SHORT => {
			},
			STATIC => {
			},
			STRICTFP => {
			},
			SUPER => {
			},
			SWITCH => {
			},
			SYNCHRONIZED => {
			},
			THIS => {
			},
			THROW => {
			},
			THROWS => {
			},
			TRANSIENT => {
			},
			TRY => {
			},
			VOID => {
			},
			VOLATILE => {
			},
			WHILE => {
			},
			YIELD => {
			},
			REQUIRES => {
			},
			TO => {
			},
			WITH => {
			},
			OPEN => {
			},
			OPENS => {
			},
			USES => {
			},
			MODULE => {
			},
			EXPORTS => {
			},
			PROVIDES => {
			},
			TRANSITIVE => {
			},
			PERMITS => {
			},
			SEALED => {
			},
			NON_SEALED => {
			},
			WHEN => crate::com::github::javaparser::java_token::Category::Keyword,
			LONG_LITERAL => {
			},
			INTEGER_LITERAL => {
			},
			DECIMAL_LITERAL => {
			},
			HEX_LITERAL => {
			},
			OCTAL_LITERAL => {
			},
			BINARY_LITERAL => {
			},
			FLOATING_POINT_LITERAL => {
			},
			DECIMAL_FLOATING_POINT_LITERAL => {
			},
			DECIMAL_EXPONENT => {
			},
			HEXADECIMAL_FLOATING_POINT_LITERAL => {
			},
			HEXADECIMAL_EXPONENT => {
			},
			CHARACTER_LITERAL => {
			},
			STRING_LITERAL => {
			},
			TEXT_BLOCK_LITERAL => {
			},
			TRUE => {
			},
			FALSE => {
			},
			NULL => {
			},
			UNNAMED_PLACEHOLDER => crate::com::github::javaparser::java_token::Category::Literal,
			IDENTIFIER => crate::com::github::javaparser::java_token::Category::Identifier,
			LPAREN => {
			},
			RPAREN => {
			},
			LBRACE => {
			},
			RBRACE => {
			},
			LBRACKET => {
			},
			RBRACKET => {
			},
			SEMICOLON => {
			},
			COMMA => {
			},
			DOT => {
			},
			ELLIPSIS => {
			},
			AT => {
			},
			DOUBLECOLON => crate::com::github::javaparser::java_token::Category::Separator,
			ASSIGN => {
			},
			LT => {
			},
			BANG => {
			},
			TILDE => {
			},
			HOOK => {
			},
			COLON => {
			},
			EQ => {
			},
			LE => {
			},
			GE => {
			},
			NE => {
			},
			SC_OR => {
			},
			SC_AND => {
			},
			INCR => {
			},
			DECR => {
			},
			PLUS => {
			},
			MINUS => {
			},
			STAR => {
			},
			SLASH => {
			},
			BIT_AND => {
			},
			BIT_OR => {
			},
			XOR => {
			},
			REM => {
			},
			LSHIFT => {
			},
			PLUSASSIGN => {
			},
			MINUSASSIGN => {
			},
			STARASSIGN => {
			},
			SLASHASSIGN => {
			},
			ANDASSIGN => {
			},
			ORASSIGN => {
			},
			XORASSIGN => {
			},
			REMASSIGN => {
			},
			LSHIFTASSIGN => {
			},
			RSIGNEDSHIFTASSIGN => {
			},
			RUNSIGNEDSHIFTASSIGN => {
			},
			ARROW => {
			},
			RUNSIGNEDSHIFT => {
			},
			RSIGNEDSHIFT => {
			},
			GT => crate::com::github::javaparser::java_token::Category::Operator,
			// The following are tokens that are only used internally by the lexer
			ENTER_JAVADOC_COMMENT => {
			},
			ENTER_MULTILINE_COMMENT => {
			},
			COMMENT_CONTENT => {
			},
			HEX_DIGITS => {
			},
			NON_UNDERSCORE_LETTER => {
			},
			UNICODE_ESCAPE => {
			},
			PART_LETTER => {
			},
			TEXT_BLOCK_CONTENT => {
			},
			ENTER_TEXT_BLOCK => {
			},
			_ => {
				return Err(AssertionError::new("Unable to categorise token kind " + kind + " -- has it recently been added to the grammar but not classified within TokenTypes.java, perhaps?"));
			}
		}
	}
}