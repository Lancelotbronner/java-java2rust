use javaparser_core::com::github::javaparser::ast::expr;
use javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_interface_declaration::ResolvedInterfaceDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration;
use javaparser_core::com::github::javaparser::resolution::model::typesystem::reference_type_impl::ReferenceTypeImpl;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::bounds::subtype_of_bound::SubtypeOfBound;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::bounds::throws_bound::ThrowsBound;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraintformulas::expression_compatible_with_type::ExpressionCompatibleWithType;
use java::util::LinkedList;
use java::util::List;
use java::util::Optional;

/// The API exposed by the TypeInference subsystem.
/// @author Federico Tomassetti
pub struct TypeInference {
	object: javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
}

impl TypeInference {
	pub fn new(type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) /* thrown(java.lang.NullPointerException | com.github.javaparser.resolution.UnsolvedSymbolException) */ -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_inference::TypeInference {
		let mut self_ = TypeInference {
			object: null,
			type_solver: null,
		};

		if type_solver == null {
			return Err(NullPointerException::new());
		}
		self_.typeSolver = type_solver;
		self_.object = ReferenceTypeImpl::new(&type_solver.get_solved_java_lang_object()?);
		self_
	}

	/// ///
	/// /// Public static methods
	/// ///
	pub fn to_method_usage(call: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr, method_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage {
		let type_inference: TypeInference = TypeInference::new(type_solver);
		let instantiation_set_opt: Optional = type_inference.instantiation_inference(call, method_declaration);
		if instantiation_set_opt.isPresent() {
			return crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_inference::TypeInference::instantiation_set_to_method_usage(method_declaration, &instantiation_set_opt.get());
		}
		return Err(IllegalArgumentException::new());
	}

	/// ///
	/// /// Public instance methods
	/// ///
	pub fn instantiation_inference(&self, method_call_expr: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr, method_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration) -> java::util::Optional {
		return self.instantiation_inference(&method_call_expr.get_arguments(), method_declaration);
	}

	pub fn instantiation_inference(&self, argument_expressions: &java::util::List, method_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration) -> java::util::Optional {
		//        if (methodCallExpr.getTypeArguments().isPresent()) {
		//            throw new IllegalArgumentException("Type inference unnecessary as type arguments have been
		// specified");
		//        }
		// Given a method invocation that provides no explicit type arguments, the process to determine whether a
		// potentially applicable generic method m is applicable is as follows:
		// - Where P1, ..., Pp (p ≥ 1) are the type parameters of m, let α1, ..., αp be inference variables, and
		//   let θ be the substitution [P1:=α1, ..., Pp:=αp].
		let Ps: List = method_declaration.get_type_parameters();
		let alphas: List = InferenceVariable::instantiate(Ps);
		let mut theta: Substitution = Substitution::empty();
		for i in 0..Ps.size() {
			theta = theta.with_pair(&Ps.get(0), &alphas.get(0));
		}
		// - An initial bound set, B0, is constructed from the declared bounds of P1, ..., Pp, as described in §18.1.3.
		let B0: BoundSet = self.bound_setup(Ps, alphas)?;
		// - For all i (1 ≤ i ≤ p), if Pi appears in the throws clause of m, then the bound throws αi is implied.
		//   These bounds, if any, are incorporated with B0 to produce a new bound set, B1.
		let mut B1: BoundSet = B0;
		for i in 0..Ps.size() {
			let Pi: ResolvedTypeParameterDeclaration = Ps.get(i);
			if self.appear_in_throws_clause(Pi, method_declaration) {
				B1 = B1.with_bound(ThrowsBound::new(&alphas.get(i)));
			}
		}
		// - A set of constraint formulas, C, is constructed as follows.
		//
		//   Let F1, ..., Fn be the formal parameter types of m, and let e1, ..., ek be the actual argument expressions
		//   of the invocation. Then:
		let Fs: List = self.formal_parameter_types(method_declaration);
		let es: List = argument_expressions;
		let mut C: Optional = Optional::empty();
		if !C.isPresent() {
			C = self.test_for_applicability_by_strict_invocation(Fs, es, theta);
		}
		if !C.isPresent() {
			C = self.test_for_applicability_by_loose_invocation(Fs, es, theta);
		}
		if !C.isPresent() {
			C = self.test_for_applicability_by_variable_arity_invocation(Fs, es, theta);
		}
		if !C.isPresent() {
			return Optional::empty();
		}
		// - C is reduced (§18.2) and the resulting bounds are incorporated with B1 to produce a new bound set, B2.
		let resulting_bounds: BoundSet = C.get().reduce(self.type_solver)?;
		let B2: BoundSet = B1.incorporate(resulting_bounds, self.type_solver)?;
		if B2.contains_false() {
			return Optional::empty();
		}
		let instantiation: Optional = B2.perform_resolution(alphas, self.type_solver)?;
		return instantiation;
	}

	/// Determine whether a potentially applicable generic method m is applicable for a method invocation that
	/// provides no explicit type arguments.
	pub fn invocation_applicability_inference(&self, method_call_expr: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr, method_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration) -> bool {
		if !method_call_expr.get_name_as_string().equals(&method_declaration.get_name()) {
			return Err(IllegalArgumentException::new());
		}
		let partial: Optional = self.instantiation_inference(method_call_expr, method_declaration);
		if !partial.isPresent() {
			return false;
		}
		let n_actual_params: i32 = method_call_expr.get_arguments().size();
		let n_formal_params: i32 = method_declaration.get_number_of_params();
		if n_actual_params != n_formal_params {
			if method_declaration.has_variadic_parameter() {
				if n_actual_params < (n_formal_params - 1) {
					return false;
				}
			} else {
				return false;
			}
		}
		//        }
		return true;
	}

	pub fn invocation_type_inference_bounds_set_b3(&self) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet {
		//   - Otherwise, the constraint formula ‹R θ → T› is reduced and incorporated with B2.
		return Err(UnsupportedOperationException::new());
	}

	pub fn invocation_type_inference(&self) /* thrown(java.lang.UnsupportedOperationException) */ {
		let B3: BoundSet = self.invocation_type_inference_bounds_set_b3()?;
		return Err(UnsupportedOperationException::new());
	}

	pub fn functional_interface_parameterization_inference(&self, lambda_expr: &javaparser_core::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr, interface_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_interface_declaration::ResolvedInterfaceDeclaration) /* thrown(java.lang.IllegalArgumentException | java.lang.UnsupportedOperationException) */ {
		// Where a lambda expression with explicit parameter types P1, ..., Pn targets a functional interface
		// type F<A1, ..., Am> with at least one wildcard type argument, then a parameterization of F may be derived
		// as the ground target type of the lambda expression as follows.
		let n: i32 = lambda_expr.get_parameters().size();
		if interface_declaration.get_type_parameters().isEmpty() {
			return Err(IllegalArgumentException::new("Functional Interface without type arguments"));
		}
		// Let Q1, ..., Qk be the parameter types of the function type of the type F<α1, ..., αm>,
		// where α1, ..., αm are fresh inference variables.
		let k: i32 = interface_declaration.get_type_parameters().size();
		let alphas: List = InferenceVariable::instantiate(&interface_declaration.get_type_parameters());
		TypeInferenceCache::record_inference_variables(self.type_solver, lambda_expr, alphas);
		if n != k {
			return Err(IllegalArgumentException::new("No valida parameterization can exist has n=" + " and k=" + k));
		}
		// Otherwise, a set of constraint formulas is formed with, for
		// all i (1 ≤ i ≤ n), ‹Pi = Qi›. This constraint formula set is reduced to form the bound set B.
		let constraint_formula_set: ConstraintFormulaSet = ConstraintFormulaSet::empty();
		for i in 0..n {
			return Err(UnsupportedOperationException::new());
		// Type pi = JavaParserFacade.get(typeSolver).convertToUsage(lambdaExpr.getParameters().get(i).getType(),
		// lambdaExpr);
		// Type qi = JavaParserFacade.get(typeSolver).convertToUsage(interfaceDeclaration.getm.get(i).getType(),
		// lambdaExpr);
		// constraintFormulaSet = constraintFormulaSet.withConstraint(new TypeSameAsType(pi, qi));
		}
		let B: BoundSet = constraint_formula_set.reduce(self.type_solver)?;
		return Err(UnsupportedOperationException::new());
	}

	/// Return if m2 is more specific than m1
	/// @param methodCall
	/// @param m1
	/// @param m2
	pub fn more_specific_method_inference(&self, method_call: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr, m1: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration, m2: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration) -> bool {
		if !m2.is_generic() {
			return Err(IllegalArgumentException::new("M2 is not generic (m2: " + m2 + ")"));
		}
		return Err(UnsupportedOperationException::new());
	}

	/// ///
	/// /// Private static methods
	/// ///
	fn instantiation_set_to_method_usage(method_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration, instantiation_set: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::instantiation_set::InstantiationSet) -> javaparser_core::com::github::javaparser::resolution::method_usage::MethodUsage {
		if instantiation_set.is_empty() {
			return MethodUsage::new(method_declaration);
		}
		let param_types: List = LinkedList::new();
		for i in 0..method_declaration.get_number_of_params() {
			param_types.add(&instantiation_set.apply(&method_declaration.get_param(i).get_type())?);
		}
		let return_type: ResolvedType = instantiation_set.apply(&method_declaration.get_return_type())?;
		return MethodUsage::new(method_declaration, param_types, return_type);
	}

	/// ///
	/// /// Private instance methods
	/// ///
	/// When inference begins, a bound set is typically generated from a list of type parameter declarations P1, ..., Pp
	/// and associated inference variables α1, ..., αp
	/// @param typeParameterDeclarations
	/// @param inferenceVariables
	/// @return
	fn bound_setup(&self, type_parameter_declarations: &java::util::List, inference_variables: &java::util::List) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet {
		if type_parameter_declarations.size() != inference_variables.size() {
			return Err(IllegalArgumentException::new());
		}
		// When inference begins, a bound set is typically generated from a list of
		// type parameter declarations P1, ..., Pp and associated inference variables α1, ..., αp.
		// Such a bound set is constructed as follows. For each l (1 ≤ l ≤ p):
		let mut bound_set: BoundSet = BoundSet::empty();
		for l in 0..type_parameter_declarations.size() {
			let Pl: ResolvedTypeParameterDeclaration = type_parameter_declarations.get(l);
			let alpha_l: InferenceVariable = inference_variables.get(l);
			if Pl.get_bounds().isEmpty() {
				bound_set = bound_set.with_bound(SubtypeOfBound::new(alpha_l, self.object));
			} else {
				for bound in Pl.get_bounds() {
					let T: ResolvedType = bound.get_type();
					let mut substitution: Substitution = Substitution::empty();
					for j in 0..type_parameter_declarations.size() {
						substitution = substitution.with_pair(&type_parameter_declarations.get(j), &inference_variables.get(j));
					}
					let TWithSubstitutions: ResolvedType = substitution.apply(T);
					bound_set = bound_set.with_bound(SubtypeOfBound::new(alpha_l, TWithSubstitutions));
					if bound_set.get_proper_upper_bounds_for(alpha_l).isEmpty() {
						bound_set = bound_set.with_bound(SubtypeOfBound::new(alpha_l, self.object));
					}
				}
			}
		}
		return bound_set;
	}

	fn appear_in_throws_clause(&self, p: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_type_parameter_declaration::ResolvedTypeParameterDeclaration, method_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration) -> bool {
		for thrown_type in method_declaration.get_specified_exceptions() {
			if thrown_type.is_type_variable() && thrown_type.as_type_variable()?.as_type_parameter().equals(p) {
				return true;
			}
		}
		return false;
	}

	fn formal_parameter_types(&self, method_declaration: &javaparser_core::com::github::javaparser::resolution::declarations::resolved_method_declaration::ResolvedMethodDeclaration) -> java::util::List {
		let types: List = LinkedList::new();
		for i in 0..method_declaration.get_number_of_params() {
			types.add(&method_declaration.get_param(i).get_type());
		}
		return types;
	}

	fn is_implicitly_typed(&self, lambda_expr: &javaparser_core::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr) -> bool {
		return lambda_expr.get_parameters().stream().anyMatch(|p| p.get_type().is_unknown_type());
	}

	fn is_inexact(&self, method_reference_expr: &javaparser_core::com::github::javaparser::ast::expr::method_reference_expr::MethodReferenceExpr) -> bool {
		return Err(UnsupportedOperationException::new());
	}

	fn is_pertinent_to_applicability(&self, argument: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression) -> bool {
		if argument.is_lambda_expr() {
			let lambda_expr: LambdaExpr = argument as LambdaExpr;
			if self.is_implicitly_typed(lambda_expr) {
				return false;
			}
		}
		if argument.is_method_reference_expr() {
			let method_reference_expr: MethodReferenceExpr = argument as MethodReferenceExpr;
			if self.is_inexact(method_reference_expr)? {
				return false;
			}
		}
		if argument.is_lambda_expr() {
			return Err(UnsupportedOperationException::new());
		}
		if argument.is_method_reference_expr() {
			return Err(UnsupportedOperationException::new());
		}
		if argument.is_lambda_expr() {
			return Err(UnsupportedOperationException::new());
		}
		if argument.is_lambda_expr() {
			return Err(UnsupportedOperationException::new());
		}
		if argument.is_enclosed_expr() {
			let enclosed_expr: EnclosedExpr = argument as EnclosedExpr;
			return self.is_pertinent_to_applicability(&enclosed_expr.get_inner())?;
		}
		if argument.is_conditional_expr() {
			let conditional_expr: ConditionalExpr = argument as ConditionalExpr;
			return self.is_pertinent_to_applicability(&conditional_expr.get_then_expr())? && self.is_pertinent_to_applicability(&conditional_expr.get_else_expr())?;
		}
		return true;
	}

	fn test_for_applicability_by_strict_invocation(&self, fs: &java::util::List, es: &java::util::List, theta: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::substitution::Substitution) -> java::util::Optional {
		let n: i32 = fs.size();
		let k: i32 = es.size();
		// ii) Fi is a primitive type but ei is not a standalone expression of a primitive type;
		if k != n {
			return Optional::empty();
		}
		for i in 0..n {
			let ei: Expression = es.get(i);
			let fi: ResolvedType = fs.get(i);
			if self.is_pertinent_to_applicability(ei)? {
				if ei.is_standalone_expression() && JavaParserFacade::get(self.type_solver).get_type(ei)?.is_primitive() && fi.is_reference_type() {
					return Optional::empty();
				}
				if fi.is_primitive() && (!ei.is_standalone_expression() || !JavaParserFacade::get(self.type_solver).get_type(ei)?.is_primitive()) {
					return Optional::empty();
				}
			}
		}
		return Optional::of(&self.constraint_set_from_arguments_substitution(fs, es, theta, k));
	}

	fn type_with_substitution(&self, original_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, substitution: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::substitution::Substitution) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return substitution.apply(original_type);
	}

	fn test_for_applicability_by_loose_invocation(&self, fs: &java::util::List, es: &java::util::List, theta: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::substitution::Substitution) -> java::util::Optional {
		let n: i32 = fs.size();
		let k: i32 = es.size();
		if k != n {
			return Optional::empty();
		}
		// Otherwise, C includes, for all i (1 ≤ i ≤ k) where ei is pertinent to applicability, ‹ei → Fi θ›.
		return Optional::of(&self.constraint_set_from_arguments_substitution(fs, es, theta, k));
	}

	fn constraint_set_from_arguments_substitution(&self, fs: &java::util::List, es: &java::util::List, theta: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::substitution::Substitution, k: i32) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula_set::ConstraintFormulaSet {
		let mut constraint_formula_set: ConstraintFormulaSet = ConstraintFormulaSet::empty();
		for i in 0..k {
			let ei: Expression = es.get(i);
			let fi: ResolvedType = fs.get(i);
			let fi_theta: ResolvedType = self.type_with_substitution(fi, theta);
			constraint_formula_set = constraint_formula_set.with_constraint(ExpressionCompatibleWithType::new(self.type_solver, ei, fi_theta));
		}
		return constraint_formula_set;
	}

	fn test_for_applicability_by_variable_arity_invocation(&self, fs: &java::util::List, es: &java::util::List, theta: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::substitution::Substitution) -> java::util::Optional {
		let k: i32 = es.size();
		// Let F'1, ..., F'k be the first k variable arity parameter types of m (§15.12.2.4). C includes,
		// for all i (1 ≤ i ≤ k) where ei is pertinent to applicability, ‹ei → F'i θ›.
		let FsFirst: List = LinkedList::new();
		for i in 0..k {
			let FFirstI: ResolvedType = if i < fs.size() { fs.get(i) } else { fs.get(fs.size() - 1) };
			FsFirst.add(FFirstI);
		}
		return Optional::of(&self.constraint_set_from_arguments_substitution(FsFirst, es, theta, k));
	}
}