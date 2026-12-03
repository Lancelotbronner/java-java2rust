use javaparser_core::com::github::javaparser::ast::node::Node;
use javaparser_core::com::github::javaparser::ast::node_list::NodeList;
use javaparser_core::com::github::javaparser::ast::stmt;
use javaparser_core::com::github::javaparser::ast::visitor::generic_visitor_with_defaults::GenericVisitorWithDefaults;
use javaparser_core::com::github::javaparser::resolution::unsolved_symbol_exception::UnsolvedSymbolException;
use javaparser_core::com::github::javaparser::resolution::types::resolved_reference_type::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;
use java::util::List;
use java::util::Optional;

/// When deciding into which scope pattern variables should be introduced, it is sometimes necessary to determine whether
/// a statement can complete normally {@see https://docs.oracle.com/javase/specs/jls/se22/html/jls-14.html#jls-14.22}.
/// The JLS specifies that a statement can complete normally only if it is reachable and specifies rules for what it
/// means for a statement to be reachable, but that part can be ignored in JavaParser since having unreachable code
/// results in a compilation error and is thus not supported. This means that all of the rules are implemented with the
/// assumption that provided nodes are reachable.
/// An example of where this is needed is for the following rule regarding pattern variables introduced by if-statements.
/// 6.3.2.2. if Statements {@see https://docs.oracle.com/javase/specs/jls/se22/html/jls-6.html#jls-6.3.2.2}:
/// The following rules apply to a statement if (e) S (§14.9.1):
/// A pattern variable is introduced by if (e) S iff (i) it is introduced by e when false and (ii) S cannot complete
/// normally.
/// This means that in this example:
/// {@code
/// if (!(x instanceof Foo f)) {
/// return;
/// }
/// System.out.println(f);
/// }
/// f will be in scope for the println call since the block making up the then-block of the if statement (S in the rule
/// above) cannot complete normally (since the last statement, return, cannot complete normally).
/// But, in this example:
/// {@code
/// if (!(x instanceof Foo f)) { }
/// }
/// f is not introduced by the if statement since the empty then-block can complete normally.
pub trait NormalCompletionVisitor: crate::com::github::javaparser::ast::visitor::generic_visitor_with_defaults::GenericVisitorWithDefaults {
	/// A switch statement whose switch block consists of switch rules can complete normally iff at least one of the
	/// following is true:
	/// - One of the switch rules introduces a switch rule expression (which is necessarily a statement
	/// expression).
	/// - One of the switch rules introduces a switch rule block that can complete normally.
	fn switch_rule_completes_normally(&self, switch_entry: &javaparser_core::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry, unused: &java::lang::Void) -> bool;
}

pub struct NormalCompletionVisitor {
	base: crate::com::github::javaparser::ast::visitor::generic_visitor_with_defaults::GenericVisitorWithDefaults,
}

impl crate::com::github::javaparser::ast::visitor::generic_visitor_with_defaults::GenericVisitorWithDefaults for NormalCompletionVisitor {
	fn default_action(&self, n: &javaparser_core::com::github::javaparser::ast::node::Node, unused: &java::lang::Void) -> java::lang::Boolean { true }
	fn default_action(&self, n: &javaparser_core::com::github::javaparser::ast::node::Node, unused: &java::lang::Void) -> java::lang::Boolean { true }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
	/// A break statement cannot complete normally.
	fn visit(&self, break_stmt: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, unused: &java::lang::Void) -> java::lang::Boolean { false }
}

impl crate::com::github::javaparser::symbolsolver::javaparsermodel::normal_completion_visitor::NormalCompletionVisitor for NormalCompletionVisitor {
	/// A switch statement whose switch block consists of switch rules can complete normally iff at least one of the
	/// following is true:
	/// - One of the switch rules introduces a switch rule expression (which is necessarily a statement
	/// expression).
	/// - One of the switch rules introduces a switch rule block that can complete normally.
	fn switch_rule_completes_normally(&self, switch_entry: &javaparser_core::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry, unused: &java::lang::Void) -> bool {
		if switch_entry.get_type().equals(javaparser_core::com::github::javaparser::ast::stmt::switch_entry::Type::Expression) {
			return true;
		}
		if switch_entry.get_statements().get_last().isPresent() && switch_entry.get_statements().get_last().get().accept(self, unused) {
			return true;
		}
		return false;
	}
}

impl NormalCompletionVisitor {
	/// @param statement should be one of: SwitchStatement, WhileStatement, DoStatement, ForStatement
	/// @return true if a break corresponding to the statement is found; false otherwise
	pub fn contains_corresponding_break(statement: &javaparser_core::com::github::javaparser::ast::stmt::statement::Statement) -> bool {
		let break_statements: List = statement.find_all(java::lang::class_of::<BreakStmt>(), |break_stmt| !break_stmt.get_label().isPresent())?;
		for break_stmt in break_statements {
			let mut maybe_parent_node: Optional = break_stmt.get_parent_node();
			while true {
				if !maybe_parent_node.isPresent() {
					return Err(IllegalStateException::new("Found AST node without a parent in subtree of Statement"));
				}
				let parent_node: Node = maybe_parent_node.get();
				if java::lang::instance_of::<SwitchStmt>(parent_node) || java::lang::instance_of::<WhileStmt>(parent_node) || java::lang::instance_of::<DoStmt>(parent_node) || java::lang::instance_of::<ForStmt>(parent_node) || java::lang::instance_of::<ForEachStmt>(parent_node) {
					if parent_node == statement {
						return true;
					} else {
						break;
					}
				}
				maybe_parent_node = maybe_parent_node.flatMap(|node| node.get_parent_node());
			}
		}
		return false;
	}

	/// From https://docs.oracle.com/javase/specs/jls/se21/html/jls-14.html#jls-14.11.2
	/// An enhanced switch statement is one where either
	/// (i) the type of the selector expression is not char, byte, short, int, Character, Byte, Short, Integer, String,
	/// or an enum type, or
	/// (ii) there is a case pattern or null literal associated with the switch block.
	/// Since this relies on resolving the type of the selector expression, it might not be possible to determine whether
	/// a given switch statement is enhanced or not. If this cannot be determined, assume that it is enhanced.
	fn is_enhanced(stmt: &javaparser_core::com::github::javaparser::ast::stmt::switch_stmt::SwitchStmt) -> bool {
		for entry in stmt.get_entries() {
			if entry.is_default() || entry.get_labels().stream().anyMatch(|label| label.is_null_literal_expr()) {
				return false;
			}
		}
		let r0 = 'try0: {
			let selector_type: ResolvedType = stmt.get_selector().calculate_resolved_type();
			if selector_type.is_primitive() {
				return false;
			}
			for non_enhanced_type_name in crate::com::github::javaparser::symbolsolver::javaparsermodel::normal_completion_visitor::nonEnhancedSwitchTypes {
				if non_enhanced_type_name.equals(&selector_type.describe()) {
					return false;
				}
			}
			if selector_type.is_reference_type() {
				let selector_ref_type: ResolvedReferenceType = match selector_type.as_reference_type() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
				if selector_ref_type.get_type_declaration().isPresent() && selector_ref_type.get_type_declaration().get().is_enum() {
					return false;
				}
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<UnsolvedSymbolException>(e) => {
				// Assume the switch is enhanced if the selector type cannot be resolved.
				return true;
			},
			Err(_) => {
				// Assume the switch is enhanced if the selector type cannot be resolved.
				return true;
			},
			Ok(_) => (),
		}
		return true;
	}
}

impl crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor for NormalCompletionVisitor {}

static nonEnhancedSwitchTypes: &[java::lang::String] = &["java.lang.Byte", "java.lang.Character", "java.lang.Integer", "java.lang.Short", "java.lang.String"];