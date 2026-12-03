use crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::isCompatibleInALooseInvocationContext;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::isProperType;
use java::util::stream::Collectors::toList;
use javaparser_core::com::github::javaparser::ast::expr::conditional_expr::ConditionalExpr;
use javaparser_core::com::github::javaparser::ast::expr::enclosed_expr::EnclosedExpr;
use javaparser_core::com::github::javaparser::ast::expr::expression::Expression;
use javaparser_core::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr;
use javaparser_core::com::github::javaparser::ast::stmt::block_stmt::BlockStmt;
use javaparser_core::com::github::javaparser::ast::stmt::return_stmt::ReturnStmt;
use javaparser_core::com::github::javaparser::ast::stmt::statement::Statement;
use javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver;
use javaparser_core::com::github::javaparser::resolution::logic::functional_interface_logic::FunctionalInterfaceLogic;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type_variable::ResolvedTypeVariable;
use crate::com::github::javaparser::symbolsolver::javaparsermodel::java_parser_facade::JavaParserFacade;
use crate::com::github::javaparser::symbolsolver::resolution::typeinference;
use javaparser_core::com::github::javaparser::utils::pair::Pair;
use java::util::HashMap;
use java::util::LinkedList;
use java::util::List;
use java::util::Map;

/// An expression is compatible in a loose invocation context with type T
/// @author Federico Tomassetti
pub trait ExpressionCompatibleWithType: crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula {
	fn get_result_expressions(&self, block_stmt: &javaparser_core::com::github::javaparser::ast::stmt::block_stmt::BlockStmt) -> java::util::List;
	fn is_compatible_in_assignment_context(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> bool;
	fn get_all_return_expressions(&self, block_stmt: &javaparser_core::com::github::javaparser::ast::stmt::block_stmt::BlockStmt) -> java::util::List;
	fn is_value_compatible_block(&self, statement: &javaparser_core::com::github::javaparser::ast::stmt::statement::Statement) -> bool;
	fn equals(&self, o: &java::lang::Object) -> bool;
	fn hash_code(&self) -> i32;
	fn to_string(&self) -> java::lang::String;
	fn replace_type_variables_with_inference_variables(&self, method_type: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::method_type::MethodType) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::method_type::MethodType;
	fn replace_type_variables_with_inference_variables(&self, original_type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, correspondences: &java::util::Map) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
}

pub struct ExpressionCompatibleWithType {
	base: crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula,
	type_solver: javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver,
	expression: javaparser_core::com::github::javaparser::ast::expr::expression::Expression,
	t: javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType,
}

impl crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula for ExpressionCompatibleWithType {
	fn reduce(&self, current_bound_set: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::bound_set::BoundSet) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ReductionResult {
		if crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_proper_type(self.T)? {
			if crate::com::github::javaparser::symbolsolver::resolution::typeinference::type_helper::TypeHelper::is_compatible_in_a_loose_invocation_context(self.type_solver, self.expression, self.T) {
				return ReductionResult::true_result();
			}
			return ReductionResult::false_result();
		}
		if self.expression.is_standalone_expression() {
			let s: ResolvedType = JavaParserFacade::get(self.type_solver).get_type(self.expression, false)?;
			return ReductionResult::empty().with_constraint(TypeCompatibleWithType::new(self.type_solver, s, self.T));
		}
		if self.expression.is_poly_expression() {
			if self.expression.is_enclosed_expr() {
				let enclosed_expr: EnclosedExpr = self.expression.as_enclosed_expr()?;
				return ReductionResult::one_constraint(ExpressionCompatibleWithType::new(self.type_solver, &enclosed_expr.get_inner(), self.T));
			}
			if self.expression.is_object_creation_expr() {
				let B3: BoundSet = TypeInference::new(self.type_solver).invocation_type_inference_bounds_set_b3()?;
				return ReductionResult::bounds(B3);
			}
			if self.expression.is_method_call_expr() {
				return Err(UnsupportedOperationException::new());
			}
			if self.expression.is_conditional_expr() {
				let conditional_expr: ConditionalExpr = self.expression.as_conditional_expr()?;
				return ReductionResult::with_constraints(ExpressionCompatibleWithType::new(self.type_solver, &conditional_expr.get_then_expr(), self.T), ExpressionCompatibleWithType::new(self.type_solver, &conditional_expr.get_else_expr(), self.T));
			}
			if self.expression.is_lambda_expr() {
				let lambda_expr: LambdaExpr = self.expression.as_lambda_expr()?;
				if !FunctionalInterfaceLogic::is_functional_interface_type(self.T)? {
					return ReductionResult::false_result();
				}
				// - Otherwise, let T' be the ground target type derived from T, as specified in §15.27.3. If §18.5.3
				//   is used to derive a functional interface type which is parameterized, then the test that
				//   F<A'1, ..., A'm> is a subtype of F<A1, ..., Am> is not performed (instead, it is asserted with a
				//   constraint formula below). Let the target function type for the lambda expression be the
				//   function type of T'. Then:
				let result: Pair<ResolvedType, Boolean> = TypeHelper::ground_target_type_of_lambda(lambda_expr, self.T, self.type_solver)?;
				let TFirst: ResolvedType = result.a;
				let mut target_function_type: MethodType = TypeHelper::get_function_type(TFirst)?;
				target_function_type = self.replace_type_variables_with_inference_variables(target_function_type);
				if result.b {
					return Err(UnsupportedOperationException::new());
				}
				if target_function_type.get_formal_argument_types().size() != lambda_expr.get_parameters().size() {
					return ReductionResult::false_result();
				}
				if target_function_type.get_return_type().is_void() {
					return Err(UnsupportedOperationException::new());
				}
				if !target_function_type.get_return_type().is_void() && lambda_expr.get_body().is_block_stmt() && !self.is_value_compatible_block(&lambda_expr.get_body()) {
					return ReductionResult::false_result();
				}
				//     - Otherwise, the constraint reduces to all of the following constraint formulas:
				let constraints: List = LinkedList::new();
				//       - If the lambda parameters have explicitly declared types F1, ..., Fn and the function type
				//         has parameter types G1, ..., Gn, then i) for all i (1 ≤ i ≤ n), ‹Fi = Gi›, and ii) ‹T' <: T›.
				let has_explicitly_declared_types: bool = lambda_expr.get_parameters().stream().anyMatch(|p| !(p.get_type().is_unknown_type()));
				if has_explicitly_declared_types {
					return Err(UnsupportedOperationException::new());
				}
				if !target_function_type.get_return_type().is_void() {
					let R: ResolvedType = target_function_type.get_return_type();
					if TypeHelper::is_proper_type(R)? {
						if lambda_expr.get_body().is_block_stmt() {
							let result_expressions: List = self.get_result_expressions(&lambda_expr.get_body().as_block_stmt()?)?;
							for e in result_expressions {
								if !self.is_compatible_in_assignment_context(e, R, self.type_solver) {
									return ReductionResult::false_result();
								}
							}
						} else {
							let e: Expression = lambda_expr.get_body().as_expression_stmt()?.get_expression();
							if !self.is_compatible_in_assignment_context(e, R, self.type_solver) {
								return ReductionResult::false_result();
							}
						}
					} else {
						if lambda_expr.get_body().is_block_stmt() {
							self.get_all_return_expressions(&lambda_expr.get_body().as_block_stmt()?).forEach(|e| constraints.add(ExpressionCompatibleWithType::new(self.type_solver, e, R)));
						} else {
							// FEDERICO: Added - Start
							for i in 0..lambda_expr.get_parameters().size() {
								let param_type: ResolvedType = target_function_type.get_formal_argument_types().get(i);
								TypeInferenceCache::add_record(self.type_solver, lambda_expr, &lambda_expr.get_parameter(i).get_name_as_string(), param_type);
							}
							// FEDERICO: Added - End
							let e: Expression = lambda_expr.get_body().as_expression_stmt()?.get_expression();
							constraints.add(ExpressionCompatibleWithType::new(self.type_solver, e, R));
						}
					}
				}
				return ReductionResult::with_constraints(constraints);
			}
			if self.expression.is_method_reference_expr() {
				return Err(UnsupportedOperationException::new());
			}
			return Err(RuntimeException::new("This should not happen"));
		}
		return Err(RuntimeException::new("This should not happen"));
	}
}

impl crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraintformulas::expression_compatible_with_type::ExpressionCompatibleWithType for ExpressionCompatibleWithType {
	fn get_result_expressions(&self, block_stmt: &javaparser_core::com::github::javaparser::ast::stmt::block_stmt::BlockStmt) -> java::util::List {
		return Err(UnsupportedOperationException::new());
	}
	fn is_compatible_in_assignment_context(&self, expression: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, r#type: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType, type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver) -> bool { r#type.is_assignable_by(&JavaParserFacade::get(type_solver).get_type(expression, false)?) }
	fn get_all_return_expressions(&self, block_stmt: &javaparser_core::com::github::javaparser::ast::stmt::block_stmt::BlockStmt) -> java::util::List { block_stmt.find_all(java::lang::class_of::<ReturnStmt>())?.stream().filter(|r| r.get_expression().isPresent()).map(|r| r.get_expression().get()).collect(&java::util::stream::Collectors::toList()) }
	fn is_value_compatible_block(&self, statement: &javaparser_core::com::github::javaparser::ast::stmt::statement::Statement) -> bool {
		if statement.is_block_stmt() {
			if !ControlFlowLogic::get_instance().can_complete_normally(statement) {
				return true;
			}
			let return_stmts: List = statement.find_all(java::lang::class_of::<ReturnStmt>())?;
			return return_stmts.stream().allMatch(|r| r.get_expression().isPresent());
		}
		return false;
	}
	fn equals(&self, o: &java::lang::Object) -> bool {
		if self == o {
			return true;
		}
		if o == null || self.getClass() != o.getClass() {
			return false;
		}
		let that: ExpressionCompatibleWithType = o as ExpressionCompatibleWithType;
		if !self.type_solver.equals(that.typeSolver) {
			return false;
		}
		if !self.expression.equals(that.expression) {
			return false;
		}
		return self.T.equals(that.T);
	}
	fn hash_code(&self) -> i32 {
		let mut result: i32 = self.type_solver.hashCode();
		result = 31 * result + self.expression.hash_code();
		result = 31 * result + self.T.hashCode();
		return result;
	}
	fn to_string(&self) -> java::lang::String { "ExpressionCompatibleWithType{" + "typeSolver=" + self.type_solver + ", expression=" + self.expression + ", T=" + self.T + '}' }
	fn replace_type_variables_with_inference_variables(&self, method_type: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::method_type::MethodType) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::method_type::MethodType {
		// Find all type variable
		let correspondences: Map = HashMap::new();
		let new_formal_argument_types: List = LinkedList::new();
		for formal_arg in method_type.get_formal_argument_types() {
			new_formal_argument_types.add(&self.replace_type_variables_with_inference_variables(formal_arg, correspondences)?);
		}
		let new_return_type: ResolvedType = self.replace_type_variables_with_inference_variables(&method_type.get_return_type(), correspondences)?;
		return MethodType::new(&method_type.get_type_parameters(), new_formal_argument_types, new_return_type, &method_type.get_exception_types());
	}
	fn replace_type_variables_with_inference_variables(&self, method_type: &crate::com::github::javaparser::symbolsolver::resolution::typeinference::method_type::MethodType) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::method_type::MethodType {
		// Find all type variable
		let correspondences: Map = HashMap::new();
		let new_formal_argument_types: List = LinkedList::new();
		for formal_arg in method_type.get_formal_argument_types() {
			new_formal_argument_types.add(&self.replace_type_variables_with_inference_variables(formal_arg, correspondences)?);
		}
		let new_return_type: ResolvedType = self.replace_type_variables_with_inference_variables(&method_type.get_return_type(), correspondences)?;
		return MethodType::new(&method_type.get_type_parameters(), new_formal_argument_types, new_return_type, &method_type.get_exception_types());
	}
}

impl ExpressionCompatibleWithType {
	pub fn new(type_solver: &javaparser_core::com::github::javaparser::resolution::type_solver::TypeSolver, expression: &javaparser_core::com::github::javaparser::ast::expr::expression::Expression, t: &javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType) -> crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraintformulas::expression_compatible_with_type::ExpressionCompatibleWithType {
		let mut self_ = ExpressionCompatibleWithType {
			base: crate::com::github::javaparser::symbolsolver::resolution::typeinference::constraint_formula::ConstraintFormula::new(),
			type_solver: null,
			expression: null,
			t: null,
		};

		self_.typeSolver = type_solver;
		self_.expression = expression;
		self_.T = t;
		self_
	}
}