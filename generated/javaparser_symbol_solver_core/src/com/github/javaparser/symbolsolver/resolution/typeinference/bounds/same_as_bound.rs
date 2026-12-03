use crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::isProperType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference;
use java::util::HashSet;
use java::util::Optional;
use java::util::Set;

/// S = T, where at least one of S or T is an inference variable: S is the same as T.
/// @author Federico Tomassetti
pub trait SameAsBound: crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound {
	fn equals(&self, o: &java::lang::Object) -> bool;
	fn to_string(&self) -> java::lang::String;
	fn hash_code(&self) -> i32;
	fn get_s(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
	fn get_t(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
}

pub struct SameAsBound {
	base: crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound,
	s: javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
	t: javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
}

impl crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound for SameAsBound {
	fn is_satisfied(&self, inference_variable_substitution: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable_substitution::InferenceVariableSubstitution) -> bool {
		return Err(UnsupportedOperationException::new());
	}
	fn is_an_instantiation(&self) -> java::util::Optional {
		if self.s.is_inference_variable() && crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_proper_type(self.t)? {
			return Optional::of(Instantiation::new(self.s as InferenceVariable, self.t));
		}
		if crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_proper_type(self.s)? && self.t.is_inference_variable() {
			return Optional::of(Instantiation::new(self.t as InferenceVariable, self.s));
		}
		return Optional::empty();
	}
	fn is_an_instantiation_for(&self, v: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable) -> bool { self.is_an_instantiation().isPresent() && self.is_an_instantiation().get().get_inference_variable().equals(v) }
	/// Given a bound of the form α &lt;: T, we say T is a proper upper bound of α.
	/// Return empty if it is not a proper upper bound. Otherwise it returns the variable of which this is an
	/// proper upper bound.
	fn is_proper_upper_bound(&self) -> java::util::Optional { Optional::empty() }
	/// Given a bound of the form T &lt;: α, we say T is a proper lower bound of α.
	/// Return empty if it is not a proper lower bound. Otherwise it returns the variable of which this is an
	/// proper lower bound.
	fn is_proper_lower_bound(&self) -> java::util::Optional { Optional::empty() }
	fn is_proper_lower_bound_for(&self, inference_variable: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable) -> java::util::Optional {
		let partial: Optional = self.is_proper_lower_bound();
		if partial.isPresent() && partial.get().get_inference_variable().equals(inference_variable) {
			return partial;
		}
		return Optional::empty();
	}
	fn is_proper_upper_bound_for(&self, inference_variable: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable) -> java::util::Optional {
		let partial: Optional = self.is_proper_upper_bound();
		if partial.isPresent() && partial.get().get_inference_variable().equals(inference_variable) {
			return partial;
		}
		return Optional::empty();
	}
	fn is_a_dependency(&self) -> bool { !self.is_an_instantiation().isPresent() }
	fn is_throws_bound_on(&self, inference_variable: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable) -> bool { false }
	fn used_inference_variables(&self) -> java::util::Set {
		let variables: Set = HashSet::new();
		variables.addAll(&TypeHelper::used_inference_variables(self.s)?);
		variables.addAll(&TypeHelper::used_inference_variables(self.t)?);
		return variables;
	}
}

impl crate::com::github::javaparser::symbolsolver::resolution::typeinference::bounds::same_as_bound::SameAsBound for SameAsBound {
	fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: SameAsBound = o as SameAsBound;
		if !self.s.equals(that.s) {
			return false;
		}
		return self.t.equals(that.t);
	}
	fn to_string(&self) -> java::lang::String { "SameAsBound{" + "s=" + self.s + ", t=" + self.t + '}' }
	fn hash_code(&self) -> i32 {
		let mut result: i32 = self.s.hashCode();
		result = 31 * result + self.t.hashCode();
		return result;
	}
	fn get_s(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType { self.s }
	fn get_t(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType { self.t }
}

impl SameAsBound {
	pub fn new(s: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, t: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) /* thrown(java.lang.IllegalArgumentException) */ -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::bounds::same_as_bound::SameAsBound {
		let mut self_ = SameAsBound {
			base: crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound::new(),
			s: null,
			t: null,
		};

		if !s.is_inference_variable() && !t.is_inference_variable() {
			return Err(IllegalArgumentException::new("One of S or T should be an inference variable"));
		}
		self_.s = s;
		self_.t = t;
		self_
	}
}