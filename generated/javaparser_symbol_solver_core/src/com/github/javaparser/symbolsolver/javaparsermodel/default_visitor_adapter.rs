use crate::com::github::javaparser::symbolsolver::javaparsermodel::*;
use java::lang::*;
use javaparser_core::com::github::javaparser::ast::*;
use javaparser_core::com::github::javaparser::ast::body::*;
use javaparser_core::com::github::javaparser::ast::comments::block_comment::BlockComment;
use javaparser_core::com::github::javaparser::ast::comments::line_comment::LineComment;
use javaparser_core::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment;
use javaparser_core::com::github::javaparser::ast::comments::traditional_javadoc_comment::TraditionalJavadocComment;
use javaparser_core::com::github::javaparser::ast::expr::*;
use javaparser_core::com::github::javaparser::ast::modules::*;
use javaparser_core::com::github::javaparser::ast::stmt::*;
use javaparser_core::com::github::javaparser::ast::r#type::*;
use javaparser_core::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;

pub struct DefaultVisitorAdapter;

impl DefaultVisitorAdapter {
	pub fn visit(&self, node: &CompilationUnit, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &PackageDeclaration, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &TypeParameter, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &LineComment, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &BlockComment, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &MarkdownComment, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ClassOrInterfaceDeclaration, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &EnumDeclaration, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &EnumConstantDeclaration, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &AnnotationDeclaration, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &AnnotationMemberDeclaration, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &FieldDeclaration, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &VariableDeclarator, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ConstructorDeclaration, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &MethodDeclaration, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &Parameter, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &InitializerDeclaration, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &TraditionalJavadocComment, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ClassOrInterfaceType, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &PrimitiveType, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ArrayType, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ArrayCreationLevel, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &IntersectionType, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &UnionType, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &VoidType, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &WildcardType, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &UnknownType, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ArrayAccessExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ArrayCreationExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ArrayInitializerExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &AssignExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &BinaryExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &CastExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ClassExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ConditionalExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &EnclosedExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &FieldAccessExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &InstanceOfExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &TypePatternExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &RecordPatternExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &MatchAllPatternExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &StringLiteralExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &IntegerLiteralExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &LongLiteralExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &CharLiteralExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &DoubleLiteralExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &BooleanLiteralExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &NullLiteralExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &MethodCallExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &NameExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ObjectCreationExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ThisExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &SuperExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &UnaryExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &VariableDeclarationExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &MarkerAnnotationExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &SingleMemberAnnotationExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &NormalAnnotationExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &MemberValuePair, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ExplicitConstructorInvocationStmt, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &LocalClassDeclarationStmt, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &LocalRecordDeclarationStmt, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &AssertStmt, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &BlockStmt, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &LabeledStmt, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &EmptyStmt, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ExpressionStmt, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &SwitchStmt, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &SwitchEntry, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &BreakStmt, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ReturnStmt, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &IfStmt, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &WhileStmt, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ContinueStmt, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &DoStmt, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ForEachStmt, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ForStmt, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ThrowStmt, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &SynchronizedStmt, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &TryStmt, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &CatchClause, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &LambdaExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &MethodReferenceExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &TypeExpr, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &NodeList, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &Name, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &SimpleName, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ImportDeclaration, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ModuleDeclaration, arg: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ModuleRequiresDirective, arg: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ModuleExportsDirective, arg: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ModuleProvidesDirective, arg: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ModuleUsesDirective, arg: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ModuleOpensDirective, arg: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &UnparsableStmt, arg: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &ReceiverParameter, arg: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &VarType, arg: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &Modifier, arg: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &SwitchExpr, arg: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &YieldStmt, arg: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &TextBlockLiteralExpr, arg: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &RecordDeclaration, arg: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &CompactConstructorDeclaration, a_boolean: &Boolean) -> ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}
}

impl GenericVisitor for DefaultVisitorAdapter {}