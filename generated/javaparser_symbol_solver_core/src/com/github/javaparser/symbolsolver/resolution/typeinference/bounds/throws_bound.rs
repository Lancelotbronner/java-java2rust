use crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable_substitution::InferenceVariableSubstitution;
use java::util::HashSet;
use java::util::Set;

/// The inference variable α appears in a throws clause.
/// A bound of the form throws α is purely informational: it directs resolution to optimize the instantiation of α so
/// that, if possible, it is not a checked exception type.
/// @author Federico Tomassetti
pub trait ThrowsBound: crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound {
	fn equals(&self, o: &java::lang::Object) -> bool;
	fn to_string(&self) -> java::lang::String;
	fn hash_code(&self) -> i32;
}

pub struct ThrowsBound {
	base: crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound,
	inference_variable: crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable,
}

impl crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound for ThrowsBound {
	fn is_satisfied(&self, inference_variable_substitution: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable_substitution::InferenceVariableSubstitution) -> bool {
		return Err(UnsupportedOperationException::new());
	}
	/// ///
	/// /// Classification of bounds
	/// ///
	/// Given a bound of the form α = T or T = α, we say T is an instantiation of α.
	/// Return empty if it is not an instantiation. Otherwise it returns the variable of which this is an
	/// instantiation.
	fn is_an_instantiation(&self) -> java::util::Optional { Optional::empty() }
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
	/// Other bounds relate two inference variables, or an inference variable to a type that contains inference
	/// variables. Such bounds, of the form S = T or S &lt;: T, are called dependencies.
	fn is_a_dependency(&self) -> bool { false }
	fn is_throws_bound_on(&self, inference_variable: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable) -> bool { inference_variable.equals(self.inferenceVariable) }
	fn used_inference_variables(&self) -> java::util::Set {
		let variables: Set = HashSet::new();
		variables.add(self.inference_variable);
		return variables;
	}
}

impl crate::com::github::javaparser::symbolsolver::resolution::typeinference::bounds::throws_bound::ThrowsBound for ThrowsBound {
	fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: ThrowsBound = o as ThrowsBound;
		return self.inference_variable.equals(that.inferenceVariable);
	}
	fn to_string(&self) -> java::lang::String { "ThrowsBound{" + "inferenceVariable=" + self.inference_variable + '}' }
	fn hash_code(&self) -> i32 { self.inference_variable.hash_code() }
}

impl ThrowsBound {
	pub fn new(inference_variable: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::bounds::throws_bound::ThrowsBound {
		let mut self_ = ThrowsBound {
			base: crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound::new(),
			inference_variable: null,
		};

		self_.inferenceVariable = inference_variable;
		self_
	}
}