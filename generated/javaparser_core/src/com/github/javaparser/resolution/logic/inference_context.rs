use crate::com::github::javaparser::resolution::type_solver::TypeSolver;
use crate::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use crate::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use crate::com::github::javaparser::resolution::types;
use java::util;
use java::util::stream::Collectors;
use java::util::stream::Stream;

/// @author Federico Tomassetti
pub struct InferenceContext {
	next_inference_variable_id: i32,
	type_solver: crate::com::github::javaparser::resolution::type_solver::TypeSolver,
	inference_variable_types: java::util::List,
	inference_variable_type_map: java::util::Map,
}

impl InferenceContext {
	pub fn new(type_solver: &crate::com::github::javaparser::resolution::type_solver::TypeSolver) -> crate::com::github::javaparser::resolution::logic::inference_context::InferenceContext {
		let mut self_ = InferenceContext {
			next_inference_variable_id: 0,
			type_solver: null,
			inference_variable_types: null,
			inference_variable_type_map: null,
		};

		self_.typeSolver = type_solver;
		self_
	}

	fn inference_variable_type_for_tp(&mut self, tp: &crate::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration) -> crate::com::github::javaparser::resolution::logic::inference_variable_type::InferenceVariableType {
		if !self.inference_variable_type_map.containsKey(&tp.get_name()) {
			let inference_variable_type: InferenceVariableType = InferenceVariableType::new({ let next_inference_variable_id_ = self.next_inference_variable_id; self.next_inference_variable_id += 1; next_inference_variable_id_ }, self.type_solver);
			self.inference_variable_types.add(inference_variable_type);
			inference_variable_type.set_corresponding_tp(tp);
			self.inference_variable_type_map.put(&tp.get_name(), inference_variable_type);
		}
		return self.inference_variable_type_map.get(&tp.get_name());
	}

	/// @return the actual with the inference variable inserted
	pub fn add_pair(&mut self, target: &mut crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType, actual: &mut crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		target = self.place_inference_variables(target)?;
		actual = self.place_inference_variables(actual)?;
		self.register_correspondance(target, actual)?;
		return target;
	}

	pub fn add_single(&mut self, actual: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return self.place_inference_variables(actual)?;
	}

	fn register_correspondance(&self, formal_type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType, actual_type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) /* thrown(com.github.javaparser.resolution.UnsolvedSymbolException | com.github.javaparser.resolution.logic.ConflictingGenericTypesException | java.lang.IllegalStateException | java.lang.UnsupportedOperationException) */ {
		if formal_type.is_reference_type() && actual_type.is_reference_type() {
			let formal_type_as_reference: ResolvedReferenceType = formal_type.as_reference_type()?;
			let mut actual_type_as_reference: ResolvedReferenceType = actual_type.as_reference_type()?;
			if !formal_type_as_reference.get_qualified_name().equals(&actual_type_as_reference.get_qualified_name()) {
				let mut ancestors: List = actual_type_as_reference.get_all_ancestors();
				/* final */ let formal_param_type_q_name: String = formal_type_as_reference.get_qualified_name();
				// Interfaces do not extend the class Object,
				// which means that if the formal parameter is of type Object,
				// all types can match including the actual type.
				let mut corresponding_formal_type: List = if "java.lang.Object".equals(formal_param_type_q_name) { Stream::concat(&ArrayList::new(&Arrays::asList(actual_type)).stream(), &ancestors.stream().map(|ancestor| ancestor.as_reference_type()).collect(&Collectors::toList()).stream()).collect(&Collectors::toList()) } else { ancestors.stream().filter(|a| a.get_qualified_name().equals(formal_param_type_q_name)).collect(&Collectors::toList()) };
				if corresponding_formal_type.isEmpty() {
					ancestors = formal_type_as_reference.get_all_ancestors();
					/* final */ let actual_param_type_qname: String = actual_type_as_reference.get_qualified_name();
					let corresponding_actual_type: List = ancestors.stream().filter(|a| a.get_qualified_name().equals(actual_param_type_qname)).collect(&Collectors::toList());
					if corresponding_actual_type.isEmpty() {
						return Err(ConflictingGenericTypesException::new(formal_type, actual_type));
					}
					corresponding_formal_type = corresponding_actual_type;
				}
				actual_type_as_reference = corresponding_formal_type.get(0).as_reference_type()?;
			}
			if formal_type_as_reference.get_qualified_name().equals(&actual_type_as_reference.get_qualified_name()) {
				if !formal_type_as_reference.type_parameters_values().isEmpty() {
					if actual_type_as_reference.is_raw_type() {// nothing to do
					} else {
						let mut i: i32 = 0;
						for formal_type_parameter in formal_type_as_reference.type_parameters_values() {
							self.register_correspondance(formal_type_parameter, &actual_type_as_reference.type_parameters_values().get(i))?;
							i += 1;
						}
					}
				}
			}
		} else if java::lang::instance_of::<InferenceVariableType>(formal_type) && !actual_type.is_primitive() {
			(formal_type as InferenceVariableType).register_equivalent_type(actual_type);
			if java::lang::instance_of::<InferenceVariableType>(actual_type) {
				(actual_type as InferenceVariableType).register_equivalent_type(formal_type);
			}
		} else if actual_type.is_null() {// nothing to do
		} else if actual_type.equals(formal_type) {// nothing to do
		} else if actual_type.is_array() && formal_type.is_array() {
			self.register_correspondance(&formal_type.as_array_type()?.get_component_type(), &actual_type.as_array_type()?.get_component_type())?;
		} else if formal_type.is_wildcard() {
			// nothing to do
			if (java::lang::instance_of::<InferenceVariableType>(actual_type)) && formal_type.as_wildcard()?.is_bounded() {
				(actual_type as InferenceVariableType).register_equivalent_type(&formal_type.as_wildcard()?.get_bounded_type()?);
				if java::lang::instance_of::<InferenceVariableType>(formal_type.as_wildcard()?.get_bounded_type()?) {
					(formal_type.as_wildcard()?.get_bounded_type()? as InferenceVariableType).register_equivalent_type(actual_type);
				}
			}
			if actual_type.is_wildcard() {
				let formal_wildcard: ResolvedWildcard = formal_type.as_wildcard()?;
				let actual_wildcard: ResolvedWildcard = actual_type.as_wildcard()?;
				if formal_wildcard.is_bounded() && java::lang::instance_of::<InferenceVariableType>(formal_wildcard.get_bounded_type()?) {
					if formal_wildcard.is_super() && actual_wildcard.is_super() {
						(formal_type.as_wildcard()?.get_bounded_type()? as InferenceVariableType).register_equivalent_type(&actual_wildcard.get_bounded_type()?);
					} else if formal_wildcard.is_extends() && actual_wildcard.is_extends() {
						(formal_type.as_wildcard()?.get_bounded_type()? as InferenceVariableType).register_equivalent_type(&actual_wildcard.get_bounded_type()?);
					}
				}
			}
			if actual_type.is_reference_type() {
				if formal_type.as_wildcard()?.is_bounded() {
					self.register_correspondance(&formal_type.as_wildcard()?.get_bounded_type()?, actual_type)?;
				}
			}
		} else if java::lang::instance_of::<InferenceVariableType>(actual_type) {
			if java::lang::instance_of::<ResolvedReferenceType>(formal_type) {
				(actual_type as InferenceVariableType).register_equivalent_type(formal_type);
			} else if java::lang::instance_of::<InferenceVariableType>(formal_type) {
				(actual_type as InferenceVariableType).register_equivalent_type(formal_type);
			}
		} else if actual_type.is_constraint() {
			let constraint_type: ResolvedLambdaConstraintType = actual_type.as_constraint_type()?;
			if java::lang::instance_of::<InferenceVariableType>(constraint_type.get_bound()) {
				(constraint_type.get_bound() as InferenceVariableType).register_equivalent_type(formal_type);
			}
		} else if actual_type.is_primitive() {
			if formal_type.is_primitive() {// nothing to do
			} else {
				let resolved_typedeclaration: ResolvedReferenceTypeDeclaration = self.type_solver.solve_type(&actual_type.as_primitive()?.get_box_type_q_name())?;
				self.register_correspondance(formal_type, ReferenceTypeImpl::new(resolved_typedeclaration))?;
			}
		} else if actual_type.is_reference_type() {
			if formal_type.is_primitive() {
				if formal_type.as_primitive()?.get_box_type_q_name().equals(&actual_type.describe()) {
					let resolved_typedeclaration: ResolvedReferenceTypeDeclaration = self.type_solver.solve_type(&formal_type.as_primitive()?.get_box_type_q_name())?;
					self.register_correspondance(ReferenceTypeImpl::new(resolved_typedeclaration), actual_type)?;
				} else {// nothing to do
				}
			} else {// nothing to do
			}
		} else if formal_type.is_reference_type() {
			let formal_type_as_reference: ResolvedReferenceType = formal_type.as_reference_type()?;
			if formal_type_as_reference.is_java_lang_object() {// nothing to do
			} else {
				return Err(UnsupportedOperationException::new(formal_type.describe() + " " + actual_type.describe()));
			}
		} else {
			return Err(UnsupportedOperationException::new(formal_type.describe() + " " + actual_type.describe()));
		}
	}

	fn place_inference_variables(&mut self, r#type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if r#type.is_wildcard() {
			if r#type.as_wildcard()?.is_extends() {
				return ResolvedWildcard::extends_bound(&self.place_inference_variables(&r#type.as_wildcard()?.get_bounded_type()?)?);
			}
			if r#type.as_wildcard()?.is_super() {
				return ResolvedWildcard::super_bound(&self.place_inference_variables(&r#type.as_wildcard()?.get_bounded_type()?)?);
			}
			return r#type;
		}
		if r#type.is_type_variable() {
			return self.inference_variable_type_for_tp(&r#type.as_type_parameter()?);
		}
		if r#type.is_reference_type() {
			return r#type.as_reference_type()?.transform_type_parameters(|tp| self.place_inference_variables(tp)?);
		}
		if r#type.is_array() {
			return ResolvedArrayType::new(&self.place_inference_variables(&r#type.as_array_type()?.get_component_type())?);
		}
		if r#type.is_null() || r#type.is_primitive() || r#type.is_void() {
			return r#type;
		}
		if r#type.is_constraint() {
			return ResolvedLambdaConstraintType::bound(&self.place_inference_variables(&r#type.as_constraint_type()?.get_bound())?);
		}
		if java::lang::instance_of::<InferenceVariableType>(r#type) {
			return r#type;
		}
		return Err(UnsupportedOperationException::new(&r#type.describe()));
	}

	pub fn resolve(&self, r#type: &crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if java::lang::instance_of::<InferenceVariableType>(r#type) {
			let inference_variable_type: InferenceVariableType = r#type as InferenceVariableType;
			return inference_variable_type.equivalent_type()?;
		}
		if r#type.is_reference_type() {
			return r#type.as_reference_type()?.transform_type_parameters(|tp| self.resolve(tp)?);
		}
		if r#type.is_null() || r#type.is_primitive() || r#type.is_void() {
			return r#type;
		}
		if r#type.is_array() {
			return ResolvedArrayType::new(&self.resolve(&r#type.as_array_type()?.get_component_type())?);
		}
		if r#type.is_wildcard() {
			if r#type.as_wildcard()?.is_extends() {
				return ResolvedWildcard::extends_bound(&self.resolve(&r#type.as_wildcard()?.get_bounded_type()?)?);
			}
			if r#type.as_wildcard()?.is_super() {
				return ResolvedWildcard::super_bound(&self.resolve(&r#type.as_wildcard()?.get_bounded_type()?)?);
			}
			return r#type;
		}
		return Err(UnsupportedOperationException::new(&r#type.describe()));
	}
}