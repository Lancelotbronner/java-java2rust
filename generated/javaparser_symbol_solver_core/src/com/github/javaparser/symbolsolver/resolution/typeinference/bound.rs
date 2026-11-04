use crate::com::github::javaparser::symbolsolver::resolution::typeinference::bounds::FalseBound;
use java::util::Optional;
use java::util::Set;

/// Bounds are defined for Inference Variables.
/// @author Federico Tomassetti
pub struct Bound;

impl Bound {
	/// ///
	/// /// Creation of bounds
	/// ///
	fn false_bound() -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound {
		return FalseBound::get_instance();
	}

	/// ///
	/// /// Satisfiability
	/// ///
	/// A bound is satisfied by an inference variable substitution if, after applying the substitution,
	/// the assertion is true.
	pub fn is_satisfied(&self, inference_variable_substitution: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable_substitution::InferenceVariableSubstitution) -> bool {}

	/// ///
	/// /// Classification of bounds
	/// ///
	/// Given a bound of the form α = T or T = α, we say T is an instantiation of α.
	/// Return empty if it is not an instantiation. Otherwise it returns the variable of which this is an
	/// instantiation.
	pub fn is_an_instantiation(&self) -> java::util::Optional {
		return Optional::empty();
	}

	fn is_an_instantiation_for(&self, v: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable) -> bool {
		return self.is_an_instantiation().isPresent() && self.is_an_instantiation().get().get_inference_variable().equals(v);
	}

	/// Given a bound of the form α &lt;: T, we say T is a proper upper bound of α.
	/// Return empty if it is not a proper upper bound. Otherwise it returns the variable of which this is an
	/// proper upper bound.
	pub fn is_proper_upper_bound(&self) -> java::util::Optional {
		return Optional::empty();
	}

	/// Given a bound of the form T &lt;: α, we say T is a proper lower bound of α.
	/// Return empty if it is not a proper lower bound. Otherwise it returns the variable of which this is an
	/// proper lower bound.
	pub fn is_proper_lower_bound(&self) -> java::util::Optional {
		return Optional::empty();
	}

	fn is_proper_lower_bound_for(&self, inference_variable: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable) -> java::util::Optional {
		let partial: Optional<ProperLowerBound> = self.is_proper_lower_bound();
		if partial.isPresent() && partial.get().get_inference_variable().equals(inference_variable) {
			return partial;
		}
		return Optional::empty();
	}

	fn is_proper_upper_bound_for(&self, inference_variable: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable) -> java::util::Optional {
		let partial: Optional<ProperUpperBound> = self.is_proper_upper_bound();
		if partial.isPresent() && partial.get().get_inference_variable().equals(inference_variable) {
			return partial;
		}
		return Optional::empty();
	}

	/// Other bounds relate two inference variables, or an inference variable to a type that contains inference
	/// variables. Such bounds, of the form S = T or S &lt;: T, are called dependencies.
	pub fn is_a_dependency(&self) -> bool {
		return false;
	}

	fn is_throws_bound_on(&self, inference_variable: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable) -> bool {
		return false;
	}

	/// ///
	/// /// Other methods
	/// ///
	pub fn used_inference_variables(&self) -> java::util::Set {}
}