use crate::com::github::javaparser::utils::Utils::assertNotNull;
use java::util::Iterator;
use java::util::Optional;

/// The range of tokens covered by this node.
pub struct TokenRange {
	begin: com::github::javaparser::java_token::JavaToken,
	end: com::github::javaparser::java_token::JavaToken,
}

impl TokenRange {
	pub static INVALID: com::github::javaparser::token_range::TokenRange = TokenRange::new(JavaToken::com::github::javaparser::java_token::JavaToken::INVALID, JavaToken::com::github::javaparser::java_token::JavaToken::INVALID);

	pub fn new(begin: &com::github::javaparser::java_token::JavaToken, end: &com::github::javaparser::java_token::JavaToken) /* thrown(java.lang.AssertionError) */ -> com::github::javaparser::token_range::TokenRange {
		self.begin = com::github::javaparser::utils::utils::Utils::assert_not_null(begin)?;
		self.end = com::github::javaparser::utils::utils::Utils::assert_not_null(end)?;
	}

	pub fn get_begin(&self) -> com::github::javaparser::java_token::JavaToken {
		return self.begin;
	}

	pub fn get_end(&self) -> com::github::javaparser::java_token::JavaToken {
		return self.end;
	}

	pub fn to_range(&self) -> /* Java */ java::util::Optional /**/ {
		if self.begin.has_range() && self.end.has_range() {
			return Optional::of(Range::new(self.begin.get_range().get().begin, self.end.get_range().get().end));
		}
		return Optional::empty();
	}

	pub fn with_begin(&self, begin: &com::github::javaparser::java_token::JavaToken) -> com::github::javaparser::token_range::TokenRange {
		return TokenRange::new(&com::github::javaparser::utils::utils::Utils::assert_not_null(begin)?, self.end);
	}

	pub fn with_end(&self, end: &com::github::javaparser::java_token::JavaToken) -> com::github::javaparser::token_range::TokenRange {
		return TokenRange::new(self.begin, &com::github::javaparser::utils::utils::Utils::assert_not_null(end)?);
	}

	pub fn to_string(&self) -> String {
		let result: StringBuilder = StringBuilder::new();
		for t in self {
			result.append(&t.get_text());
		}
		return result.toString();
	}

	pub fn iterator(&self) -> /* Java */ java::util::Iterator /**/ {
		return Anon::new();
	}
}

impl /* Java */ java::lang::Iterable /**/ for TokenRange {}

struct Anon;

impl Anon {
	pub fn has_next(&self) -> bool {
		return has_next;
	}

	pub fn next(&self) -> com::github::javaparser::java_token::JavaToken {
		let retval: JavaToken = current;
		if current == null {
			return Err(IllegalStateException::new("Attempting to move past end of range."));
		}
		if current == end {
			has_next = false;
		}
		current = current.get_next_token().orElse(null);
		if current == null && has_next {
			return Err(IllegalStateException::new("End token is not linked to begin token."));
		}
		return retval;
	}
}