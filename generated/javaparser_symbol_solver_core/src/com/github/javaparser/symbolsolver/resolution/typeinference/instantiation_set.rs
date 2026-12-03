use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util::LinkedList;
use java::util::List;

/// @author Federico Tomassetti
pub struct InstantiationSet {
	instantiations: java::util::List,
}

impl InstantiationSet {
	pub fn all_inference_variables_are_resolved(&self, bound_set: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet) -> bool {
		return Err(UnsupportedOperationException::new());
	}

	pub fn empty() -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::instantiation_set::InstantiationSet {
		return crate::com::github::javaparser::symbolsolver::resolution::typeinference::instantiation_set::EMPTY;
	}

	fn new() -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::instantiation_set::InstantiationSet {
		let mut self_ = InstantiationSet {
			instantiations: null,
		};

		self_.instantiations = LinkedList::new();
		self_
	}

	pub fn with_instantiation(&self, instantiation: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::instantiation::Instantiation) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::instantiation_set::InstantiationSet {
		let new_instance: InstantiationSet = InstantiationSet::new();
		new_instance.instantiations.addAll(self.instantiations);
		new_instance.instantiations.add(instantiation);
		return new_instance;
	}

	pub fn is_empty(&self) -> bool {
		return self.instantiations.isEmpty();
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: InstantiationSet = o as InstantiationSet;
		return self.instantiations.equals(that.instantiations);
	}

	pub fn hash_code(&self) -> i32 {
		return self.instantiations.hashCode();
	}

	pub fn to_string(&self) -> java::lang::String {
		return "InstantiationSet{" + "instantiations=" + self.instantiations + '}';
	}

	pub fn apply(&self, r#type: &mut javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		for instantiation in self.instantiations {
			r#type = r#type.replace_type_variables(&instantiation.get_inference_variable().get_type_parameter_declaration()?, &instantiation.get_proper_type());
		}
		return r#type;
	}
}

static EMPTY: crate::com::github::javaparser::symbolsolver::resolution::typeinference::instantiation_set::InstantiationSet = InstantiationSet::new();