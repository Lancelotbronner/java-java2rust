use javaparser_core::com::github::javaparser::ast::expr::expression::Expression;
use javaparser_core::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_reference_type_declaration::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::logic::functional_interface_logic::FunctionalInterfaceLogic;
use javaparser_core::com::github::javaparser::resolution::model::symbol_reference::SymbolReference;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::lazy_type::LazyType;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use javaparser_core::com::github::javaparser::utils::pair::Pair;
use java::util;

/// The term "type" is used loosely in this chapter to include type-like syntax that contains inference variables.
/// Assertions that involve inference
/// variables are assertions about every proper type that can be produced by replacing each inference variable with
/// a proper type.
/// @author Federico Tomassetti
pub struct TypeHelper;

impl TypeHelper {
	/// The term proper type excludes such "types" that mention inference variables.
	pub fn is_proper_type(r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		if java::lang::instance_of::<InferenceVariable>(r#type) {
			return false;
		}
		if java::lang::instance_of::<ResolvedReferenceType>(r#type) {
			let reference_type: ResolvedReferenceType = r#type as ResolvedReferenceType;
			return reference_type.type_parameters_values().stream().allMatch(|it| crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_proper_type(it)?);
		}
		if java::lang::instance_of::<LazyType>(r#type) {
			return r#type.as_reference_type()?.type_parameters_values().stream().allMatch(|it| crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_proper_type(it)?);
		}
		if java::lang::instance_of::<ResolvedWildcard>(r#type) {
			let wildcard: ResolvedWildcard = r#type as ResolvedWildcard;
			if wildcard.is_bounded() {
				return crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_proper_type(&wildcard.get_bounded_type()?)?;
			}
			return true;
		}
		if r#type.is_primitive() {
			return true;
		}
		if r#type.is_type_variable() {
			// FIXME I am not sure...
			return false;
		}
		if r#type.is_array() {
			return crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_proper_type(&r#type.as_array_type()?.get_component_type())?;
		}
		return Err(UnsupportedOperationException::new(&r#type.toString()));
	}

	/// see https://docs.oracle.com/javase/specs/jls/se8/html/jls-5.html#jls-5.3
	/// @param expression
	/// @param t
	/// @return
	pub fn is_compatible_in_a_strict_invocation_context(expression: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, t: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		return Err(UnsupportedOperationException::new());
	}

	/// see https://docs.oracle.com/javase/specs/jls/se8/html/jls-5.html#jls-5.3
	/// @param expression
	/// @param t
	/// @return
	pub fn is_compatible_in_a_loose_invocation_context(type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver, expression: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, t: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		// invocation context with type " + t);
		return crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_compatible_in_a_loose_invocation_context(&JavaParserFacade::get(type_solver).get_type(expression)?, t);
	}

	/// see https://docs.oracle.com/javase/specs/jls/se8/html/jls-5.html#jls-5.3
	/// @param s
	/// @param t
	/// @return
	pub fn is_compatible_in_a_loose_invocation_context(s: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, t: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		if s.equals(t) {
			return true;
		}
		if s.is_primitive() && t.is_primitive() && crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::are_compatible_through_widening_primitive_conversion(s, t) {
			return true;
		}
		if s.is_reference_type() && t.is_reference_type() && crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::are_compatible_through_widening_reference_conversion(s, t)? {
			return true;
		}
		if s.is_primitive() && t.is_reference_type() && crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::are_compatible_through_widening_reference_conversion(&crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::to_boxed_type(&s.as_primitive()?)?, t)? {
			return true;
		}
		if s.is_reference_type() && s.as_reference_type()?.is_unboxable() && t.is_primitive() && crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::are_compatible_through_widening_primitive_conversion(&s.as_reference_type()?.to_unboxed_type().get(), t) {
			return true;
		}
		// A value of the null type (the null reference is the only such value) may be assigned to any reference type
		if s.is_null() && t.is_reference_type() {
			return true;
		}
		// TODO FIXME
		return t.is_assignable_by(s);
	}

	pub fn to_boxed_type(primitive_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new());
	}

	// get the resolved boxed type of the specified primitive type
	pub fn to_boxed_type(primitive_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_primitive_type::ResolvedPrimitiveType, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let type_declaration: SymbolReference<ResolvedReferenceTypeDeclaration> = type_solver.try_to_solve_type(&primitive_type.get_box_type_q_name());
		return ReferenceTypeImpl::new(&type_declaration.get_corresponding_declaration());
	}

	pub fn are_compatible_through_widening_reference_conversion(s: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, t: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		let corresponding_primitive_type_for_s: Optional = Arrays::stream(&ResolvedPrimitiveType::values()).filter(|pt| pt.get_box_type_q_name().equals(&s.as_reference_type()?.get_qualified_name())).findFirst();
		if !corresponding_primitive_type_for_s.isPresent() {
			return false;
		}
		return Err(UnsupportedOperationException::new("areCompatibleThroughWideningReferenceConversion s=" + s + ", t=" + t));
	}

	pub fn are_compatible_through_widening_primitive_conversion(s: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, t: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> bool {
		if s.is_primitive() && t.is_primitive() {
			return s.is_assignable_by(t);
		}
		return false;
	}

	pub fn used_inference_variables(r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> java::util::Set {
		if r#type.is_inference_variable() {
			return HashSet::new(&Arrays::asList(r#type as InferenceVariable));
		}
		if r#type.is_reference_type() {
			let res: Set = HashSet::new();
			for tp in r#type.as_reference_type()?.type_parameters_values() {
				res.addAll(&crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::used_inference_variables(tp)?);
			}
			return res;
		}
		return Err(UnsupportedOperationException::new(&r#type.toString()));
	}

	/// See JLS 4.10.4. Least Upper Bound.
	/// The least upper bound, or "lub", of a set of reference types is a shared supertype that is more specific than
	/// any other shared supertype (that is, no other shared supertype is a subtype of the least upper bound).
	pub fn least_upper_bound(types: &java::util::Set) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		let logic: LeastUpperBoundLogic = LeastUpperBoundLogic::of();
		return logic.lub(types)?;
	}

	/// See JLS 15.27.3. Type of a Lambda Expression
	/// @return
	pub fn ground_target_type_of_lambda(lambda_expr: &javaparser_core::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr, t: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::utils::pair::Pair {
		// The ground target type is derived from T as follows:
		//
		let mut used18_5_3: bool = false;
		let wildcard_parameterized: bool = t.as_reference_type()?.type_parameters_values().stream().anyMatch(|tp| tp.is_wildcard());
		if wildcard_parameterized {
			if lambda_expr.is_explicitly_typed() {
				used18_5_3 = true;
				return Err(UnsupportedOperationException::new());
			}
			return Pair::new(&crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::non_wildcard_parameterization_of(&t.as_reference_type()?, type_solver)?, used18_5_3);
		}
		// - Otherwise, the ground target type is T.
		return Pair::new(t, used18_5_3);
	}

	/// See JLS 9.9
	fn non_wildcard_parameterization_of(original_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType {
		let original_type_declaration: ResolvedReferenceTypeDeclaration = original_type.get_type_declaration().orElseThrow(|| RuntimeException::new("TypeDeclaration unexpectedly empty."));
		let TIs: List = LinkedList::new();
		let AIs: List = original_type.type_parameters_values();
		let TPs: List = original_type_declaration.get_type_parameters();
		// Let P1...Pn be the type parameters of I with corresponding bounds B1...Bn. For all i (1 ≤ i ≤ n),
		// Ti is derived according to the form of Ai:
		let object: ResolvedReferenceType = ReferenceTypeImpl::new(&type_solver.get_solved_java_lang_object()?);
		for i in 0..AIs.size() {
			let Ai: ResolvedType = AIs.get(i);
			let mut Ti: ResolvedType = null;
			if !Ai.is_wildcard() {
				Ti = Ai;
			}
			if Ti == null && Ai.is_wildcard() && Ai.as_wildcard()?.mention(&original_type_declaration.get_type_parameters())? {
				return Err(IllegalArgumentException::new());
			}
			if Ti == null {
				let Bi: ResolvedType = if TPs.get(i).has_lower_bound() { TPs.get(i).get_lower_bound()? } else { object };
				if Ai.is_wildcard() && !Ai.as_wildcard()?.is_bounded() {
					Ti = Bi;
				} else if Ai.is_wildcard() && Ai.as_wildcard()?.is_upper_bounded() {
					let Ui: ResolvedType = Ai.as_wildcard()?.get_bounded_type()?;
					Ti = crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::glb(HashSet::new(&Arrays::asList(Ui, Bi)))?;
				} else if Ai.is_wildcard() && Ai.as_wildcard()?.is_lower_bounded() {
					Ti = Ai.as_wildcard()?.get_bounded_type()?;
				} else {
					return Err(RuntimeException::new("This should not happen"));
				}
			}
			TIs.add(Ti);
		}
		return ReferenceTypeImpl::new(original_type_declaration, TIs);
	}

	pub fn get_function_type(r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::method_type::MethodType {
		let mu: Optional = FunctionalInterfaceLogic::get_functional_method(r#type);
		if mu.isPresent() {
			return MethodType::from_method_usage(&mu.get());
		}
		return Err(IllegalArgumentException::new());
	}

	/// See JLS 5.1.10. Capture Conversion.
	pub fn glb(types: &java::util::Set) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		if types.isEmpty() {
			return Err(IllegalArgumentException::new());
		}
		if types.size() == 1 {
			return types.iterator().next();
		}
		return ResolvedIntersectionType::new(types);
	}
}