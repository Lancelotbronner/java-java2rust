use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::body::parameter::Parameter;
use crate::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
use crate::com::github::javaparser::ast::expr;
use crate::com::github::javaparser::ast::stmt::expression_stmt::ExpressionStmt;
use crate::com::github::javaparser::ast::stmt::for_each_stmt::ForEachStmt;
use crate::com::github::javaparser::ast::stmt::for_stmt::ForStmt;
use crate::com::github::javaparser::ast::stmt::try_stmt::TryStmt;
use crate::com::github::javaparser::ast::r#type::var_type::VarType;
use crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter;
use crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator;
use java::util::Optional;

pub struct VarValidator {
	var_allowed_in_lambda_parameters: bool,
}

impl VarValidator {
	pub fn new(var_allowed_in_lambda_parameters: bool) -> crate::com::github::javaparser::ast::validator::language_level_validations::chunks::var_validator::VarValidator {
		let mut self_ = VarValidator {
			var_allowed_in_lambda_parameters: false,
		};

		self_.varAllowedInLambdaParameters = var_allowed_in_lambda_parameters;
		self_
	}

	pub fn accept(&self, node: &crate::com::github::javaparser::ast::r#type::var_type::VarType, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		// };
		if node.has_parent_node() && java::lang::instance_of::<TypePatternExpr>(node.get_parent_node().get()) {
			return;
		}
		// All allowed locations are within a VariableDeclaration inside a VariableDeclarationExpr inside something
		// else.
		let variable_declarator: Optional = node.find_ancestor(java::lang::class_of::<VariableDeclarator>());
		if !variable_declarator.isPresent() {
			// Java 11's var in lambda's
			if self.var_allowed_in_lambda_parameters {
				let valid: bool = node.find_ancestor(java::lang::class_of::<Parameter>()).flat_map(Node::getParentNode).map(|p: &Node| java::lang::instance_of::<LambdaExpr>(p)).or_else(false);
				if valid {
					return;
				}
			}
			self.report_illegal_position(node, reporter);
			return;
		}
		variable_declarator.ifPresent(|vd| {
			if vd.get_type().is_array_type() {
				reporter.report(vd, "\"var\" cannot have extra array brackets.");
			}
			let variable_declaration_expr: Optional = vd.get_parent_node();
			if !variable_declaration_expr.isPresent() {
				self.report_illegal_position(node, reporter);
				return;
			}
			variable_declaration_expr.ifPresent(|vde_node| {
				if !(java::lang::instance_of::<VariableDeclarationExpr>(vde_node)) {
					self.report_illegal_position(node, reporter);
					return;
				}
				let vde: VariableDeclarationExpr = vde_node as VariableDeclarationExpr;
				if vde.get_variables().size() > 1 {
					reporter.report(vde, "\"var\" only takes a single variable.");
				}
				let container: Optional = vde_node.get_parent_node();
				if !container.isPresent() {
					self.report_illegal_position(node, reporter);
					return;
				}
				container.ifPresent(|c| {
					let position_is_fine: bool = java::lang::instance_of::<ForStmt>(c) || java::lang::instance_of::<ForEachStmt>(c) || java::lang::instance_of::<ExpressionStmt>(c) || java::lang::instance_of::<TryStmt>(c);
					if !position_is_fine {
						self.report_illegal_position(node, reporter);
					}
					// A local variable declaration ends up inside an ExpressionStmt.
					if java::lang::instance_of::<ExpressionStmt>(c) {
						if !vd.get_initializer().isPresent() {
							reporter.report(node, "\"var\" needs an initializer.");
						}
						vd.get_initializer().ifPresent(|initializer| {
							if java::lang::instance_of::<NullLiteralExpr>(initializer) {
								reporter.report(node, "\"var\" cannot infer type from just null.");
							}
							if java::lang::instance_of::<ArrayInitializerExpr>(initializer) {
								reporter.report(node, "\"var\" cannot infer array types.");
							}
						});
					}
				});
			});
		});
	}

	fn report_illegal_position(&self, n: &crate::com::github::javaparser::ast::r#type::var_type::VarType, reporter: &crate::com::github::javaparser::ast::validator::problem_reporter::ProblemReporter) {
		reporter.report(n, "\"var\" is not allowed here.");
	}
}

impl crate::com::github::javaparser::ast::validator::typed_validator::TypedValidator for VarValidator {}

impl java::util::function::BiConsumer for VarValidator {}