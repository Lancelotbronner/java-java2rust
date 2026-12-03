use crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f;
use java::util::Objects;

/// Simply a pair of objects.
/// @param <A> type of object a.
/// @param <B> type of object b.
pub struct Pair<A, B> {
	a: A,
	b: B,
}

impl<A, B> Pair {
	pub fn new(a: A, b: B) -> crate::com::github::javaparser::utils::pair::Pair {
		let mut self_ = Pair {
			a: null,
			b: null,
		};

		self_.a = a;
		self_.b = b;
		self_
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let pair: Pair<?, ?> = o as Pair<?, ?>;
		if !Objects::equals(self.a, pair.a) {
			return false;
		}
		if !Objects::equals(self.b, pair.b) {
			return false;
		}
		return true;
	}

	pub fn hash_code(&self) -> i32 {
		let result: i32 = if self.a != null { self.a.hashCode() } else { 0 };
		return 31 * result + (if self.b != null { self.b.hashCode() } else { 0 });
	}

	pub fn to_string(&self) -> java::lang::String {
		return crate::com::github::javaparser::utils::code_generation_utils::CodeGenerationUtils::f("<%s, %s>", self.a, self.b);
	}
}