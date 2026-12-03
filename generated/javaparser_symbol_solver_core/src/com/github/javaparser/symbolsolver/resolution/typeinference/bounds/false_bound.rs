use crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable_substitution::InferenceVariableSubstitution;
use java::util::Collections;
use java::util::Set;

/// No valid choice of inference variables exists.
/// @author Federico Tomassetti
pub trait FalseBound: crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound {
	fn to_string(&self) -> java::lang::String;
}

pub struct FalseBound {
	base: crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound,
}

impl crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound for FalseBound {
	fn is_satisfied(&self, inference_variable_substitution: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable_substitution::InferenceVariableSubstitution) -> bool { false }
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
	fn is_throws_bound_on(&self, inference_variable: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable) -> bool { false }
	fn used_inference_variables(&self) -> java::util::Set { Collections::emptySet() }
}

impl crate::com::github::javaparser::symbolsolver::resolution::typeinference::bounds::false_bound::FalseBound for FalseBound {
	fn to_string(&self) -> java::lang::String { "FalseBound{}" }
}

impl FalseBound {
	fn new() -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::bounds::false_bound::FalseBound {
		let mut self_ = FalseBound {
			base: crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound::new(),
		};
		self_
	}

	pub fn get_instance() -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::bounds::false_bound::FalseBound {
		return crate::com::github::javaparser::symbolsolver::resolution::typeinference::bounds::false_bound::INSTANCE;
	}
}

static INSTANCE: crate::com::github::javaparser::symbolsolver::resolution::typeinference::bounds::false_bound::FalseBound = FalseBound::new();