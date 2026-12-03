use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;

/// @author Federico Tomassetti
pub struct ProperUpperBound {
	inference_variable: crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable,
	proper_type: javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
}

impl ProperUpperBound {
	pub fn new(inference_variable: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable, proper_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::proper_upper_bound::ProperUpperBound {
		let mut self_ = ProperUpperBound {
			inference_variable: null,
			proper_type: null,
		};

		self_.inferenceVariable = inference_variable;
		self_.properType = proper_type;
		self_
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: ProperUpperBound = o as ProperUpperBound;
		if !self.inference_variable.equals(that.inferenceVariable) {
			return false;
		}
		return self.proper_type.equals(that.properType);
	}

	pub fn hash_code(&self) -> i32 {
		let mut result: i32 = self.inference_variable.hash_code();
		result = 31 * result + self.proper_type.hashCode();
		return result;
	}

	pub fn to_string(&self) -> java::lang::String {
		return "ProperUpperBound{" + "inferenceVariable=" + self.inference_variable + ", properType=" + self.proper_type + '}';
	}

	pub fn get_inference_variable(&self) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable {
		return self.inference_variable;
	}

	pub fn get_proper_type(&self) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return self.proper_type;
	}
}