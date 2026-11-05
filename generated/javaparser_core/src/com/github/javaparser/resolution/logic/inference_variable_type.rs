use crate::com::github::javaparser::resolution::type_solver::TypeSolver;
use crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use crate::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use crate::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::resolution::types::resolved_type_variable::ResolvedTypeVariable;
use crate::com::github::javaparser::resolution::types::resolved_wildcard::ResolvedWildcard;
use java::util::HashSet;
use java::util::Set;
use java::util::stream::Collectors;

/// An element using during type inference.
/// @author Federico Tomassetti
pub struct InferenceVariableType {
	id: i32,
	corresponding_tp: crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration,
	equivalent_types: java::util::Set,
	type_solver: crate::com::github::javaparser::resolution::type_solver::TypeSolver,
	super_types: java::util::Set,
}

impl InferenceVariableType {
	pub fn to_string(&self) -> java::lang::String {
		return "InferenceVariableType{" + "id=" + self.id + '}';
	}

	pub fn set_corresponding_tp(&mut self, corresponding_tp: &crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration) {
		self.correspondingTp = corresponding_tp;
	}

	pub fn register_equivalent_type(&self, r#type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) {
		self.equivalentTypes.add(r#type);
	}

	pub fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if !(java::lang::instance_of::<InferenceVariableType>(o)) {
			return false;
		}
		let that: InferenceVariableType = o as InferenceVariableType;
		return self.id == that.id;
	}

	pub fn hash_code(&self) -> i32 {
		return self.id;
	}

	pub fn new(id: i32, type_solver: &crate::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::resolution::logic::inference_variable_type::InferenceVariableType {
		let mut self_ = InferenceVariableType {
			id: 0,
			corresponding_tp: null,
			equivalent_types: null,
			type_solver: null,
			super_types: null,
		};

		self_.id = id;
		self_.typeSolver = type_solver;
		self_
	}

	pub fn describe(&self) -> java::lang::String {
		return "InferenceVariable_" + self.id;
	}

	pub fn is_assignable_by(&self, other: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		return Err(UnsupportedOperationException::new());
	}

	fn concrete_equivalent_types_also_indirectly(&self, considered: &java::util::Set, inference_variable_type: &crate::com::github::javaparser::resolution::logic::inference_variable_type::InferenceVariableType) -> java::util::Set {
		considered.add(inference_variable_type);
		let result: Set = HashSet::new();
		result.addAll(&inference_variable_type.equivalentTypes.stream().filter(|t| !t.is_type_variable() && !(java::lang::instance_of::<InferenceVariableType>(t))).collect(&Collectors::toSet()));
		inference_variable_type.equivalentTypes.stream().filter(|t| java::lang::instance_of::<InferenceVariableType>(t)).forEach(|t| {
			let ivt: InferenceVariableType = t as InferenceVariableType;
			if !considered.contains(ivt) {
				result.addAll(&self.concrete_equivalent_types_also_indirectly(considered, ivt));
			}
		});
		return result;
	}

	pub fn equivalent_type(&self) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let concrete_equivalent: Set = self.concrete_equivalent_types_also_indirectly(HashSet::new(), self);
		if concrete_equivalent.isEmpty() {
			if self.corresponding_tp == null {
				return ReferenceTypeImpl::new(&self.type_solver.get_solved_java_lang_object());
			}
			return ResolvedTypeVariable::new(self.corresponding_tp);
		}
		if concrete_equivalent.size() == 1 {
			return concrete_equivalent.iterator().next();
		}
		let not_type_variables: Set = self.equivalent_types.stream().filter(|t| !t.is_type_variable() && !self.has_inference_variables(t)).collect(&Collectors::toSet());
		if not_type_variables.size() == 1 {
			return not_type_variables.iterator().next();
		}
		if not_type_variables.size() == 0 && !self.super_types.isEmpty() {
			if self.super_types.size() == 1 {
				return self.super_types.iterator().next();
			}
			return Err(IllegalStateException::new("Super types are: " + self.super_types));
		}
		return Err(IllegalStateException::new("Equivalent types are: " + self.equivalent_types));
	}

	fn has_inference_variables(&self, r#type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		if java::lang::instance_of::<InferenceVariableType>(r#type) {
			return true;
		}
		if r#type.is_reference_type() {
			let ref_type: ResolvedReferenceType = r#type.as_reference_type()?;
			for t in ref_type.type_parameters_values() {
				if self.has_inference_variables(t)? {
					return true;
				}
			}
			return false;
		}
		if r#type.is_wildcard() {
			let wildcard_type: ResolvedWildcard = r#type.as_wildcard()?;
			return self.has_inference_variables(&wildcard_type.get_bounded_type()?)?;
		}
		return false;
	}
}

impl crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType for InferenceVariableType {}