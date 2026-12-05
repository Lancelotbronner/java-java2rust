use crate::com::github::javaparser::*;
use java::lang::*;
use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use java::util::Iterator;
use java::util::Optional;

/// The range of tokens covered by this node.
pub struct TokenRange {
	begin: JavaToken,
	end: JavaToken,
}

impl TokenRange {
	pub fn new(begin: &JavaToken, end: &JavaToken) /* thrown(java.lang.AssertionError) */ -> TokenRange {
		let mut self_ = TokenRange {
			begin: null,
			end: null,
		};

		self_.begin = crate::com::github::javaparser::utils::utils::Utils::assert_not_null(begin)?;
		self_.end = crate::com::github::javaparser::utils::utils::Utils::assert_not_null(end)?;
		self_
	}

	pub fn get_begin(&self) -> JavaToken {
		return self.begin;
	}

	pub fn get_end(&self) -> JavaToken {
		return self.end;
	}

	pub fn to_range(&self) -> Optional {
		if self.begin.has_range() && self.end.has_range() {
			return Optional::of(Range::new(self.begin.get_range().get().begin, self.end.get_range().get().end));
		}
		return Optional::empty();
	}

	pub fn with_begin(&self, begin: &JavaToken) -> TokenRange {
		return TokenRange::new(&crate::com::github::javaparser::utils::utils::Utils::assert_not_null(begin)?, self.end);
	}

	pub fn with_end(&self, end: &JavaToken) -> TokenRange {
		return TokenRange::new(self.begin, &crate::com::github::javaparser::utils::utils::Utils::assert_not_null(end)?);
	}

	pub fn to_string(&self) -> String {
		let result: StringBuilder = StringBuilder::new();
		for t in self {
			result.append(&t.get_text());
		}
		return result.toString();
	}

	pub fn iterator(&self) -> Iterator {
		return Anon::new();
	}
}

impl Iterable for TokenRange {}

pub static INVALID: TokenRange = TokenRange::new(crate::com::github::javaparser::java_token::INVALID, crate::com::github::javaparser::java_token::INVALID);

struct Anon;

impl Anon {
	pub fn has_next(&self) -> bool {
		return has_next;
	}

	pub fn next(&self) -> JavaToken {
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