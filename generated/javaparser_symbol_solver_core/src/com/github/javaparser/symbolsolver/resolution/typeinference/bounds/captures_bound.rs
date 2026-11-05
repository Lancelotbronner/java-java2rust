use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable_substitution::InferenceVariableSubstitution;
use java::util::List;
use java::util::Set;

/// Capture(G&lt;A1, ..., An&gt;): The variables α1, ..., αn represent the result of capture conversion (§5.1.10)
/// applied to G&lt;A1, ..., An&gt; (where A1, ..., An may be types or wildcards and may mention inference variables).
/// @author Federico Tomassetti
pub trait CapturesBound: crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound {
	fn get_inference_variables(&self) -> java::util::List;
	fn get_types_or_wildcards(&self) -> java::util::List;
	fn equals(&self, o: &java::lang::Object) -> bool;
	fn hash_code(&self) -> i32;
	fn to_string(&self) -> java::lang::String;
}

pub struct CapturesBound {
	base: crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound,
	inference_variables: java::util::List,
	types_or_wildcards: java::util::List,
}

impl crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound for CapturesBound {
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
	fn is_throws_bound_on(&self, inference_variable: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable) -> bool { false }
	fn used_inference_variables(&self) -> java::util::Set {
		return Err(UnsupportedOperationException::new());
	}
}

impl crate::com::github::javaparser::symbolsolver::resolution::typeinference::bounds::captures_bound::CapturesBound for CapturesBound {
	fn get_inference_variables(&self) -> java::util::List { self.inference_variables }
	fn get_types_or_wildcards(&self) -> java::util::List { self.types_or_wildcards }
	fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: CapturesBound = o as CapturesBound;
		if !self.inference_variables.equals(that.inferenceVariables) {
			return false;
		}
		return self.types_or_wildcards.equals(that.typesOrWildcards);
	}
	fn hash_code(&self) -> i32 {
		let mut result: i32 = self.inference_variables.hashCode();
		result = 31 * result + self.types_or_wildcards.hashCode();
		return result;
	}
	fn to_string(&self) -> java::lang::String { "CapturesBound{" + "inferenceVariables=" + self.inference_variables + ", typesOrWildcards=" + self.types_or_wildcards + '}' }
}

impl CapturesBound {
	pub fn new(inference_variables: &java::util::List, types_or_wildcards: &java::util::List) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::bounds::captures_bound::CapturesBound {
		let mut self_ = CapturesBound {
			base: crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound::Bound::new(),
			inference_variables: null,
			types_or_wildcards: null,
		};

		self_.inferenceVariables = inference_variables;
		self_.typesOrWildcards = types_or_wildcards;
		self_
	}
}