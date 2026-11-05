use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util::LinkedList;
use java::util::List;

/// @author Federico Tomassetti
pub struct InferenceVariableSubstitution {
	inference_variables: java::util::List,
	types: java::util::List,
}

impl InferenceVariableSubstitution {
	pub fn empty() -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable_substitution::InferenceVariableSubstitution {
		return crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable_substitution::EMPTY;
	}

	fn new() -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable_substitution::InferenceVariableSubstitution {
		let mut self_ = InferenceVariableSubstitution {
			inference_variables: null,
			types: null,
		};

		self_.inferenceVariables = LinkedList::new();
		self_.types = LinkedList::new();
		self_
	}

	pub fn with_pair(&self, inference_variable: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable::InferenceVariable, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable_substitution::InferenceVariableSubstitution {
		let new_instance: InferenceVariableSubstitution = InferenceVariableSubstitution::new();
		new_instance.inferenceVariables.addAll(self.inferenceVariables);
		new_instance.types.addAll(self.types);
		new_instance.inferenceVariables.add(inference_variable);
		new_instance.types.add(r#type);
		return new_instance;
	}
}

static EMPTY: crate::com::github::javaparser::symbolsolver::resolution::typeinference::inference_variable_substitution::InferenceVariableSubstitution = InferenceVariableSubstitution::new();