use crate::com::github::javaparser::resolution::TypeSolver;
use crate::com::github::javaparser::resolution::declarations::ResolvedTypeParameterDeclaration;
use crate::com::github::javaparser::resolution::model::typesystem::ReferenceTypeImpl;
use crate::com::github::javaparser::resolution::types::ResolvedReferenceType;
use crate::com::github::javaparser::resolution::types::ResolvedType;
use crate::com::github::javaparser::resolution::types::ResolvedTypeVariable;
use crate::com::github::javaparser::resolution::types::ResolvedWildcard;
use java::util::HashSet;
use java::util::Set;
use java::util::stream::Collectors;

/// An element using during type inference.
/// @author Federico Tomassetti
pub struct InferenceVariableType {
	id: i32,
	corresponding_tp: com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration,
	equivalent_types: HashSet<com::github::javaparser::resolution::types::resolved_type::ResolvedType>,
	type_solver: com::github::javaparser::resolution::type_solver::TypeSolver,
	super_types: HashSet<com::github::javaparser::resolution::types::resolved_type::ResolvedType>,
}

impl InferenceVariableType {
	pub fn to_string(&self) -> String {
		return format!("InferenceVariableType{id={a0 = self.id}{a1 = '}'}");
	}

	pub fn set_corresponding_tp(&mut self, corresponding_tp: &com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration) {
		self.correspondingTp = corresponding_tp;
	}

	pub fn register_equivalent_type(&self, type_: &com::github::javaparser::resolution::types::resolved_type::ResolvedType) {
		self.equivalentTypes.add(type_);
	}

	pub fn equals(&self, o: ()) -> bool {
		if self == o {
			return true;
		}
		if !(o instanceof InferenceVariableType) {
			return false;
		}
		let that: InferenceVariableType = o as InferenceVariableType;
		return self.id == that.id;
	}

	pub fn hash_code(&self) -> i32 {
		return self.id;
	}

	pub fn new(id: i32, type_solver: &com::github::javaparser::resolution::type_solver::TypeSolver) -> com::github::javaparser::resolution::logic::inference_variable_type::InferenceVariableType {
		self.id = id;
		self.typeSolver = type_solver;
	}

	pub fn describe(&self) -> String {
		return format!("InferenceVariable_{a0 = self.id}");
	}

	pub fn is_assignable_by(&self, other: &com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		return Err(UnsupportedOperationException::new());
	}

	fn concrete_equivalent_types_also_indirectly(&self, considered: HashSet<com::github::javaparser::resolution::logic::inference_variable_type::InferenceVariableType>, inference_variable_type: &com::github::javaparser::resolution::logic::inference_variable_type::InferenceVariableType) -> HashSet<com::github::javaparser::resolution::types::resolved_type::ResolvedType> {
		considered.add(inference_variable_type);
		let result: HashSet<ResolvedType> = HashSet::new();
		result.addAll(&inference_variable_type.equivalentTypes.stream().filter(|t| !t.is_type_variable() && !(t instanceof InferenceVariableType)).collect(&Collectors::toSet()));
		inference_variable_type.equivalentTypes.stream().filter(|t| t instanceof InferenceVariableType).forEach(|t| {
			let ivt: InferenceVariableType = t as InferenceVariableType;
			if !considered.contains(ivt) {
				result.addAll(&self.concrete_equivalent_types_also_indirectly(considered, ivt));
			}
		});
		return result;
	}

	pub fn equivalent_type(&self) -> com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let concrete_equivalent: HashSet<ResolvedType> = self.concrete_equivalent_types_also_indirectly(HashSet::new(), self);
		if concrete_equivalent.isEmpty() {
			if self.corresponding_tp == null {
				return ReferenceTypeImpl::new(&self.type_solver.get_solved_java_lang_object());
			}
			return ResolvedTypeVariable::new(self.corresponding_tp);
		}
		if concrete_equivalent.size() == 1 {
			return concrete_equivalent.iterator().next();
		}
		let not_type_variables: HashSet<ResolvedType> = self.equivalent_types.stream().filter(|t| !t.is_type_variable() && !self.has_inference_variables(t)).collect(&Collectors::toSet());
		if not_type_variables.size() == 1 {
			return not_type_variables.iterator().next();
		}
		if not_type_variables.size() == 0 && !self.super_types.isEmpty() {
			if self.super_types.size() == 1 {
				return self.super_types.iterator().next();
			}
			return Err(IllegalStateException::new(format!("Super types are: {a0 = self.super_types}")));
		}
		return Err(IllegalStateException::new(format!("Equivalent types are: {a0 = self.equivalent_types}")));
	}

	fn has_inference_variables(&self, type_: &com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		if type_ instanceof InferenceVariableType {
			return true;
		}
		if type_.is_reference_type() {
			let ref_type: ResolvedReferenceType = type_.as_reference_type()?;
			for t in ref_type.type_parameters_values() {
				if self.has_inference_variables(t)? {
					return true;
				}
			}
			return false;
		}
		if type_.is_wildcard() {
			let wildcard_type: ResolvedWildcard = type_.as_wildcard()?;
			return self.has_inference_variables(&wildcard_type.get_bounded_type()?)?;
		}
		return false;
	}
}

impl com::github::javaparser::resolution::types::resolved_type::ResolvedType for InferenceVariableType {}