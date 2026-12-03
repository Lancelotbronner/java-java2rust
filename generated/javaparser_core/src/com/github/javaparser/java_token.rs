use crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f;
use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use crate::com::github::javaparser::ast::generated::Generated;
use crate::com::github::javaparser::utils::line_separator::LineSeparator;
use java::util::List;
use java::util::Optional;

/// A token from a parsed source file.
/// (Awkwardly named "Java"Token since JavaCC already generates an internal class Token.)
/// It is a node in a double linked list called token list.
pub struct JavaToken {
	range: crate::com::github::javaparser::range::Range,
	kind: i32,
	text: java::lang::String,
	previous_token: crate::com::github::javaparser::java_token::JavaToken,
	next_token: crate::com::github::javaparser::java_token::JavaToken,
}

impl JavaToken {
	fn new() -> crate::com::github::javaparser::java_token::JavaToken {
		let mut self_ = JavaToken::new(null, 0, "INVALID", null, null);
		self_
	}

	pub fn new(kind: i32, text: &java::lang::String) -> crate::com::github::javaparser::java_token::JavaToken {
		let mut self_ = JavaToken::new(null, kind, text, null, null);
		self_
	}

	fn new(token: &crate::com::github::javaparser::token::Token, tokens: &java::util::List) -> crate::com::github::javaparser::java_token::JavaToken {
		let mut self_ = JavaToken {
			range: null,
			kind: 0,
			text: null,
			previous_token: null,
			next_token: null,
		};

		// You could be puzzled by the following lines
		//
		// The reason why these lines are necessary is the fact that Java is ambiguous. There are cases where the
		// sequence of characters ">>>" and ">>" should be recognized as the single tokens ">>>" and ">>". In other
		// cases however we want to split those characters in single GT tokens (">").
		//
		// For example, in expressions ">>" and ">>>" are valid, while when defining types we could have this:
		//
		// List<List<Set<String>>>>
		//
		// You can see that the sequence ">>>>" should be interpreted as four consecutive ">" tokens closing a type
		// parameter list.
		//
		// The JavaCC handle this case by first recognizing always the longest token, and then depending on the context
		// putting back the unused chars in the stream. However in those cases the token provided is invalid: it has an
		// image corresponding to the text originally recognized, without considering that after some characters could
		// have been put back into the stream.
		//
		// So in the case of:
		//
		// List<List<Set<String>>>>
		// ___   -> recognized as ">>>", then ">>" put back in the stream but Token(type=GT, image=">>>") passed to this
		// class
		// ___  -> recognized as ">>>", then ">>" put back in the stream but Token(type=GT, image=">>>") passed to this
		// class
		// __  -> recognized as ">>", then ">" put back in the stream but Token(type=GT, image=">>") passed to this
		// class
		// _  -> Token(type=GT, image=">") good!
		//
		// So given the image could be wrong but the type is correct, we look at the type of the token and we fix
		// the image. Everybody is happy and we can keep this horrible thing as our little secret.
		let mut range: Range = Range::range(token.beginLine, token.beginColumn, token.endLine, token.endColumn);
		let mut text: String = token.image;
		if token.kind == GeneratedJavaParserConstants.GT {
			range = Range::range(token.beginLine, token.beginColumn, token.endLine, token.beginColumn);
			text = ">";
		} else if token.kind == GeneratedJavaParserConstants.RSIGNEDSHIFT {
			range = Range::range(token.beginLine, token.beginColumn, token.endLine, token.beginColumn + 1);
			text = ">>";
		}
		self_.range = range;
		self_.kind = token.kind;
		self_.text = text;
		if !tokens.isEmpty() {
			/* final */ let previous_token: JavaToken = tokens.get(tokens.size() - 1);
			self_.previousToken = previous_token;
			previous_token.nextToken = self_;
		} else {
			self_.previous_token = null;
		}
		self_
	}

	pub fn new(kind: i32) -> crate::com::github::javaparser::java_token::JavaToken {
		let mut self_ = JavaToken {
			range: null,
			kind: 0,
			text: null,
			previous_token: null,
			next_token: null,
		};

		let mut content: String = GeneratedJavaParserConstants.tokenImage[kind];
		if content.startsWith("\"") {
			content = content.substring(1, content.length() - 1);
		}
		if TokenTypes::is_end_of_line_token(kind) {
			content = crate::com::github::javaparser::utils::line_separator::LineSeparator::System.as_raw_string();
		} else if TokenTypes::is_whitespace(kind) {
			content = " ";
		}
		self_.kind = kind;
		self_.text = content;
		self_
	}

	pub fn new(range: &crate::com::github::javaparser::range::Range, kind: i32, text: &java::lang::String, previous_token: &crate::com::github::javaparser::java_token::JavaToken, next_token: &crate::com::github::javaparser::java_token::JavaToken) /* thrown(java.lang.AssertionError) */ -> crate::com::github::javaparser::java_token::JavaToken {
		let mut self_ = JavaToken {
			range: null,
			kind: 0,
			text: null,
			previous_token: null,
			next_token: null,
		};

		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(text)?;
		self_.range = range;
		self_.kind = kind;
		self_.text = text;
		self_.previousToken = previous_token;
		self_.nextToken = next_token;
		self_
	}

	pub fn get_range(&self) -> java::util::Optional {
		return Optional::ofNullable(self.range);
	}

	/*
	     * Returns true if the token has a range
	     */
	pub fn has_range(&self) -> bool {
		return self.get_range().isPresent();
	}

	pub fn get_kind(&self) -> i32 {
		return self.kind;
	}

	fn set_kind(&mut self, kind: i32) {
		self.kind = kind;
	}

	pub fn get_text(&self) -> java::lang::String {
		return self.text;
	}

	pub fn get_next_token(&self) -> java::util::Optional {
		return Optional::ofNullable(self.next_token);
	}

	pub fn get_previous_token(&self) -> java::util::Optional {
		return Optional::ofNullable(self.previous_token);
	}

	pub fn set_range(&mut self, range: &crate::com::github::javaparser::range::Range) {
		self.range = range;
	}

	pub fn set_text(&mut self, text: &java::lang::String) {
		self.text = text;
	}

	pub fn as_string(&self) -> java::lang::String {
		return self.text;
	}

	/// @return the token range that goes from the beginning to the end of the token list this token is a part of.
	pub fn to_token_range(&self) -> crate::com::github::javaparser::token_range::TokenRange {
		return TokenRange::new(&self.find_first_token(), &self.find_last_token());
	}

	pub fn to_string(&self) -> java::lang::String {
		let text: String = self.get_text().replace("\n", "\\n").replace("\r", "\\r").replace("\r\n", "\\r\\n").replace("\t", "\\t");
		return crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("\"%s\"   <%s>   %s", text, &self.get_kind(), &self.get_range().map(Range::toString).orElse("(?)-(?)"));
	}

	/// Used by the parser while constructing nodes. No tokens should be invalid when the parser is done.
	pub fn valid(&self) -> bool {
		return !self.invalid();
	}

	/// Used by the parser while constructing nodes. No tokens should be invalid when the parser is done.
	pub fn invalid(&self) -> bool {
		return self == crate::com::github::javaparser::java_token::INVALID;
	}

	pub fn get_category(&self) -> crate::com::github::javaparser::java_token::Category {
		return TokenTypes::get_category(self.kind)?;
	}

	/// Inserts newToken into the token list just before this token.
	pub fn insert(&mut self, new_token: &mut crate::com::github::javaparser::java_token::JavaToken) /* thrown(java.lang.AssertionError) */ {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(new_token)?;
		self.get_previous_token().ifPresent(|p| {
			p.nextToken = new_token;
			new_token.previousToken = p;
		});
		self.previous_token = new_token;
		new_token.nextToken = self;
	}

	/// Inserts newToken into the token list just after this token.
	pub fn insert_after(&mut self, new_token: &mut crate::com::github::javaparser::java_token::JavaToken) /* thrown(java.lang.AssertionError) */ {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(new_token)?;
		self.get_next_token().ifPresent(|n| {
			n.previousToken = new_token;
			new_token.nextToken = n;
		});
		self.next_token = new_token;
		new_token.previousToken = self;
	}

	/// Links the tokens around the current token together, making the current token disappear from the list.
	pub fn delete_token(&self) {
		/* final */ let next_token: Optional = self.get_next_token();
		/* final */ let previous_token: Optional = self.get_previous_token();
		previous_token.ifPresent(|p| p.nextToken = next_token.orElse(null));
		next_token.ifPresent(|n| n.previousToken = previous_token.orElse(null));
	}

	/// Replaces the current token with newToken.
	pub fn replace_token(&self, new_token: &crate::com::github::javaparser::java_token::JavaToken) /* thrown(java.lang.AssertionError) */ {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(new_token)?;
		self.get_previous_token().ifPresent(|p| {
			p.nextToken = new_token;
			new_token.previousToken = p;
		});
		self.get_next_token().ifPresent(|n| {
			n.previousToken = new_token;
			new_token.nextToken = n;
		});
	}

	/// @return the last token in the token list.
	pub fn find_last_token(&self) -> crate::com::github::javaparser::java_token::JavaToken {
		let mut current: JavaToken = self;
		while current.get_next_token().isPresent() {
			current = current.get_next_token().get();
		}
		return current;
	}

	/// @return the first token in the token list.
	pub fn find_first_token(&self) -> crate::com::github::javaparser::java_token::JavaToken {
		let mut current: JavaToken = self;
		while current.get_previous_token().isPresent() {
			current = current.get_previous_token().get();
		}
		return current;
	}

	pub fn hash_code(&self) -> i32 {
		let mut result: i32 = self.kind;
		result = 31 * result + self.text.hashCode();
		return result;
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let java_token: JavaToken = o as JavaToken;
		if self.kind != java_token.kind {
			return false;
		}
		if !self.text.equals(java_token.text) {
			return false;
		}
		return true;
	}
}

pub static INVALID: crate::com::github::javaparser::java_token::JavaToken = JavaToken::new();

pub enum Category {
	WhitespaceNoEol,
	Eol,
	Comment,
	Identifier,
	Keyword,
	Literal,
	Separator,
	Operator
}

impl Category {
	pub fn is_whitespace_or_comment(&self) -> bool {
		return self.is_whitespace() || self == Category::Comment;
	}

	pub fn is_whitespace(&self) -> bool {
		return self == Category::WhitespaceNoEol || self == Category::Eol;
	}

	pub fn is_end_of_line(&self) -> bool {
		return self == Category::Eol;
	}

	pub fn is_comment(&self) -> bool {
		return self == Category::Comment;
	}

	pub fn is_whitespace_but_not_end_of_line(&self) -> bool {
		return self == Category::WhitespaceNoEol;
	}

	pub fn is_identifier(&self) -> bool {
		return self == Category::Identifier;
	}

	pub fn is_keyword(&self) -> bool {
		return self == Category::Keyword;
	}

	pub fn is_literal(&self) -> bool {
		return self == Category::Literal;
	}

	pub fn is_separator(&self) -> bool {
		return self == Category::Separator;
	}

	pub fn is_operator(&self) -> bool {
		return self == Category::Operator;
	}
}

pub enum Kind {
	Eof,
	Space,
	WindowsEol,
	UnixEol,
	OldMacEol,
	SingleLineComment,
	EnterJavadocComment,
	EnterMultilineComment,
	JavadocComment,
	MultiLineComment,
	CommentContent,
	Abstract,
	Assert,
	Boolean,
	Break,
	Byte,
	Case,
	Catch,
	Char,
	Class,
	Const,
	Continue,
	Default,
	Do,
	Double,
	Else,
	Enum,
	Extends,
	False,
	Final,
	Finally,
	Float,
	For,
	Goto,
	If,
	Implements,
	Import,
	Instanceof,
	Int,
	Interface,
	Long,
	Native,
	New,
	NonSealed,
	Null,
	Package,
	Permits,
	Private,
	Protected,
	Public,
	Record,
	Return,
	Sealed,
	Short,
	Static,
	Strictfp,
	Super,
	Switch,
	Synchronized,
	This,
	Throw,
	Throws,
	Transient,
	True,
	Try,
	Void,
	Volatile,
	While,
	Yield,
	Requires,
	To,
	With,
	Open,
	Opens,
	Uses,
	Module,
	Exports,
	Provides,
	Transitive,
	When,
	LongLiteral,
	IntegerLiteral,
	DecimalLiteral,
	HexLiteral,
	OctalLiteral,
	BinaryLiteral,
	FloatingPointLiteral,
	DecimalFloatingPointLiteral,
	DecimalExponent,
	HexadecimalFloatingPointLiteral,
	HexadecimalExponent,
	HexDigits,
	UnicodeEscape,
	CharacterLiteral,
	StringLiteral,
	EnterTextBlock,
	TextBlockLiteral,
	TextBlockContent,
	Identifier,
	NonUnderscoreLetter,
	PartLetter,
	Lparen,
	Rparen,
	Lbrace,
	Rbrace,
	Lbracket,
	Rbracket,
	Semicolon,
	Comma,
	Dot,
	Ellipsis,
	At,
	Doublecolon,
	Assign,
	Lt,
	Bang,
	Tilde,
	Hook,
	Colon,
	Arrow,
	Eq,
	Ge,
	Le,
	Ne,
	ScAnd,
	ScOr,
	Incr,
	Decr,
	Plus,
	Minus,
	Star,
	Slash,
	BitAnd,
	BitOr,
	Xor,
	Rem,
	Lshift,
	Plusassign,
	Minusassign,
	Starassign,
	Slashassign,
	Andassign,
	Orassign,
	Xorassign,
	Remassign,
	Lshiftassign,
	Rsignedshiftassign,
	Runsignedshiftassign,
	Runsignedshift,
	Rsignedshift,
	Gt,
	CtrlZ,
	UnnamedPlaceholder
}

impl Kind {
	pub fn kind(self) -> i32 {
		match self {
			Kind::Eof => 0,
			Kind::Space => 1,
			Kind::WindowsEol => 2,
			Kind::UnixEol => 3,
			Kind::OldMacEol => 4,
			Kind::SingleLineComment => 5,
			Kind::EnterJavadocComment => 6,
			Kind::EnterMultilineComment => 7,
			Kind::JavadocComment => 8,
			Kind::MultiLineComment => 9,
			Kind::CommentContent => 10,
			Kind::Abstract => 11,
			Kind::Assert => 12,
			Kind::Boolean => 13,
			Kind::Break => 14,
			Kind::Byte => 15,
			Kind::Case => 16,
			Kind::Catch => 17,
			Kind::Char => 18,
			Kind::Class => 19,
			Kind::Const => 20,
			Kind::Continue => 21,
			Kind::Default => 22,
			Kind::Do => 23,
			Kind::Double => 24,
			Kind::Else => 25,
			Kind::Enum => 26,
			Kind::Extends => 27,
			Kind::False => 28,
			Kind::Final => 29,
			Kind::Finally => 30,
			Kind::Float => 31,
			Kind::For => 32,
			Kind::Goto => 33,
			Kind::If => 34,
			Kind::Implements => 35,
			Kind::Import => 36,
			Kind::Instanceof => 37,
			Kind::Int => 38,
			Kind::Interface => 39,
			Kind::Long => 40,
			Kind::Native => 41,
			Kind::New => 42,
			Kind::NonSealed => 43,
			Kind::Null => 44,
			Kind::Package => 45,
			Kind::Permits => 46,
			Kind::Private => 47,
			Kind::Protected => 48,
			Kind::Public => 49,
			Kind::Record => 50,
			Kind::Return => 51,
			Kind::Sealed => 52,
			Kind::Short => 53,
			Kind::Static => 54,
			Kind::Strictfp => 55,
			Kind::Super => 56,
			Kind::Switch => 57,
			Kind::Synchronized => 58,
			Kind::This => 59,
			Kind::Throw => 60,
			Kind::Throws => 61,
			Kind::Transient => 62,
			Kind::True => 63,
			Kind::Try => 64,
			Kind::Void => 65,
			Kind::Volatile => 66,
			Kind::While => 67,
			Kind::Yield => 68,
			Kind::Requires => 69,
			Kind::To => 70,
			Kind::With => 71,
			Kind::Open => 72,
			Kind::Opens => 73,
			Kind::Uses => 74,
			Kind::Module => 75,
			Kind::Exports => 76,
			Kind::Provides => 77,
			Kind::Transitive => 78,
			Kind::When => 79,
			Kind::LongLiteral => 80,
			Kind::IntegerLiteral => 81,
			Kind::DecimalLiteral => 82,
			Kind::HexLiteral => 83,
			Kind::OctalLiteral => 84,
			Kind::BinaryLiteral => 85,
			Kind::FloatingPointLiteral => 86,
			Kind::DecimalFloatingPointLiteral => 87,
			Kind::DecimalExponent => 88,
			Kind::HexadecimalFloatingPointLiteral => 89,
			Kind::HexadecimalExponent => 90,
			Kind::HexDigits => 91,
			Kind::UnicodeEscape => 92,
			Kind::CharacterLiteral => 93,
			Kind::StringLiteral => 94,
			Kind::EnterTextBlock => 95,
			Kind::TextBlockLiteral => 96,
			Kind::TextBlockContent => 97,
			Kind::Identifier => 98,
			Kind::NonUnderscoreLetter => 99,
			Kind::PartLetter => 100,
			Kind::Lparen => 101,
			Kind::Rparen => 102,
			Kind::Lbrace => 103,
			Kind::Rbrace => 104,
			Kind::Lbracket => 105,
			Kind::Rbracket => 106,
			Kind::Semicolon => 107,
			Kind::Comma => 108,
			Kind::Dot => 109,
			Kind::Ellipsis => 110,
			Kind::At => 111,
			Kind::Doublecolon => 112,
			Kind::Assign => 113,
			Kind::Lt => 114,
			Kind::Bang => 115,
			Kind::Tilde => 116,
			Kind::Hook => 117,
			Kind::Colon => 118,
			Kind::Arrow => 119,
			Kind::Eq => 120,
			Kind::Ge => 121,
			Kind::Le => 122,
			Kind::Ne => 123,
			Kind::ScAnd => 124,
			Kind::ScOr => 125,
			Kind::Incr => 126,
			Kind::Decr => 127,
			Kind::Plus => 128,
			Kind::Minus => 129,
			Kind::Star => 130,
			Kind::Slash => 131,
			Kind::BitAnd => 132,
			Kind::BitOr => 133,
			Kind::Xor => 134,
			Kind::Rem => 135,
			Kind::Lshift => 136,
			Kind::Plusassign => 137,
			Kind::Minusassign => 138,
			Kind::Starassign => 139,
			Kind::Slashassign => 140,
			Kind::Andassign => 141,
			Kind::Orassign => 142,
			Kind::Xorassign => 143,
			Kind::Remassign => 144,
			Kind::Lshiftassign => 145,
			Kind::Rsignedshiftassign => 146,
			Kind::Runsignedshiftassign => 147,
			Kind::Runsignedshift => 148,
			Kind::Rsignedshift => 149,
			Kind::Gt => 150,
			Kind::CtrlZ => 151,
			Kind::UnnamedPlaceholder => 152,
		}
	}

	pub fn value_of(kind: i32) -> crate::com::github::javaparser::java_token::Kind {
		match kind {
			152 => Kind::UnnamedPlaceholder,
			151 => Kind::CtrlZ,
			150 => Kind::Gt,
			149 => Kind::Rsignedshift,
			148 => Kind::Runsignedshift,
			147 => Kind::Runsignedshiftassign,
			146 => Kind::Rsignedshiftassign,
			145 => Kind::Lshiftassign,
			144 => Kind::Remassign,
			143 => Kind::Xorassign,
			142 => Kind::Orassign,
			141 => Kind::Andassign,
			140 => Kind::Slashassign,
			139 => Kind::Starassign,
			138 => Kind::Minusassign,
			137 => Kind::Plusassign,
			136 => Kind::Lshift,
			135 => Kind::Rem,
			134 => Kind::Xor,
			133 => Kind::BitOr,
			132 => Kind::BitAnd,
			131 => Kind::Slash,
			130 => Kind::Star,
			129 => Kind::Minus,
			128 => Kind::Plus,
			127 => Kind::Decr,
			126 => Kind::Incr,
			125 => Kind::ScOr,
			124 => Kind::ScAnd,
			123 => Kind::Ne,
			122 => Kind::Le,
			121 => Kind::Ge,
			120 => Kind::Eq,
			119 => Kind::Arrow,
			118 => Kind::Colon,
			117 => Kind::Hook,
			116 => Kind::Tilde,
			115 => Kind::Bang,
			114 => Kind::Lt,
			113 => Kind::Assign,
			112 => Kind::Doublecolon,
			111 => Kind::At,
			110 => Kind::Ellipsis,
			109 => Kind::Dot,
			108 => Kind::Comma,
			107 => Kind::Semicolon,
			106 => Kind::Rbracket,
			105 => Kind::Lbracket,
			104 => Kind::Rbrace,
			103 => Kind::Lbrace,
			102 => Kind::Rparen,
			101 => Kind::Lparen,
			100 => Kind::PartLetter,
			99 => Kind::NonUnderscoreLetter,
			98 => Kind::Identifier,
			97 => Kind::TextBlockContent,
			96 => Kind::TextBlockLiteral,
			95 => Kind::EnterTextBlock,
			94 => Kind::StringLiteral,
			93 => Kind::CharacterLiteral,
			92 => Kind::UnicodeEscape,
			91 => Kind::HexDigits,
			90 => Kind::HexadecimalExponent,
			89 => Kind::HexadecimalFloatingPointLiteral,
			88 => Kind::DecimalExponent,
			87 => Kind::DecimalFloatingPointLiteral,
			86 => Kind::FloatingPointLiteral,
			85 => Kind::BinaryLiteral,
			84 => Kind::OctalLiteral,
			83 => Kind::HexLiteral,
			82 => Kind::DecimalLiteral,
			81 => Kind::IntegerLiteral,
			80 => Kind::LongLiteral,
			79 => Kind::When,
			78 => Kind::Transitive,
			77 => Kind::Provides,
			76 => Kind::Exports,
			75 => Kind::Module,
			74 => Kind::Uses,
			73 => Kind::Opens,
			72 => Kind::Open,
			71 => Kind::With,
			70 => Kind::To,
			69 => Kind::Requires,
			68 => Kind::Yield,
			67 => Kind::While,
			66 => Kind::Volatile,
			65 => Kind::Void,
			64 => Kind::Try,
			63 => Kind::True,
			62 => Kind::Transient,
			61 => Kind::Throws,
			60 => Kind::Throw,
			59 => Kind::This,
			58 => Kind::Synchronized,
			57 => Kind::Switch,
			56 => Kind::Super,
			55 => Kind::Strictfp,
			54 => Kind::Static,
			53 => Kind::Short,
			52 => Kind::Sealed,
			51 => Kind::Return,
			50 => Kind::Record,
			49 => Kind::Public,
			48 => Kind::Protected,
			47 => Kind::Private,
			46 => Kind::Permits,
			45 => Kind::Package,
			44 => Kind::Null,
			43 => Kind::NonSealed,
			42 => Kind::New,
			41 => Kind::Native,
			40 => Kind::Long,
			39 => Kind::Interface,
			38 => Kind::Int,
			37 => Kind::Instanceof,
			36 => Kind::Import,
			35 => Kind::Implements,
			34 => Kind::If,
			33 => Kind::Goto,
			32 => Kind::For,
			31 => Kind::Float,
			30 => Kind::Finally,
			29 => Kind::Final,
			28 => Kind::False,
			27 => Kind::Extends,
			26 => Kind::Enum,
			25 => Kind::Else,
			24 => Kind::Double,
			23 => Kind::Do,
			22 => Kind::Default,
			21 => Kind::Continue,
			20 => Kind::Const,
			19 => Kind::Class,
			18 => Kind::Char,
			17 => Kind::Catch,
			16 => Kind::Case,
			15 => Kind::Byte,
			14 => Kind::Break,
			13 => Kind::Boolean,
			12 => Kind::Assert,
			11 => Kind::Abstract,
			10 => Kind::CommentContent,
			9 => Kind::MultiLineComment,
			8 => Kind::JavadocComment,
			7 => Kind::EnterMultilineComment,
			6 => Kind::EnterJavadocComment,
			5 => Kind::SingleLineComment,
			4 => Kind::OldMacEol,
			3 => Kind::UnixEol,
			2 => Kind::WindowsEol,
			1 => Kind::Space,
			0 => Kind::Eof,
			_ => {
				return Err(IllegalArgumentException::new(&crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("Token kind %i is unknown.", kind)));
			}
		}
	}

	pub fn is_primitive(&self) -> bool {
		return self == Kind::Byte || self == Kind::Char || self == Kind::Short || self == Kind::Int || self == Kind::Long || self == Kind::Float || self == Kind::Double;
	}

	pub fn get_kind(&self) -> i32 {
		return self.kind;
	}
}