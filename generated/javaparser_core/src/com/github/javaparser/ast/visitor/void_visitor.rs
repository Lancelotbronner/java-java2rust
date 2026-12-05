use crate::com::github::javaparser::ast::visitor::*;
use crate::com::github::javaparser::ast::*;
use crate::com::github::javaparser::ast::body::*;
use crate::com::github::javaparser::ast::comments::block_comment::BlockComment;
use crate::com::github::javaparser::ast::comments::line_comment::LineComment;
use crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment;
use crate::com::github::javaparser::ast::comments::traditional_javadoc_comment::TraditionalJavadocComment;
use crate::com::github::javaparser::ast::expr::*;
use crate::com::github::javaparser::ast::modules::*;
use crate::com::github::javaparser::ast::stmt::*;
use crate::com::github::javaparser::ast::r#type::*;

/// A visitor that does not return anything.
/// @author Julio Vilmar Gesser
pub trait VoidVisitor<A> {
	fn visit(&self, n: &NodeList, arg: A);

	fn visit(&self, n: &AnnotationDeclaration, arg: A);

	fn visit(&self, n: &AnnotationMemberDeclaration, arg: A);

	fn visit(&self, n: &ArrayAccessExpr, arg: A);

	fn visit(&self, n: &ArrayCreationExpr, arg: A);

	fn visit(&self, n: &ArrayCreationLevel, arg: A);

	fn visit(&self, n: &ArrayInitializerExpr, arg: A);

	fn visit(&self, n: &ArrayType, arg: A);

	fn visit(&self, n: &AssertStmt, arg: A);

	fn visit(&self, n: &AssignExpr, arg: A);

	fn visit(&self, n: &BinaryExpr, arg: A);

	fn visit(&self, n: &BlockComment, arg: A);

	fn visit(&self, n: &BlockStmt, arg: A);

	fn visit(&self, n: &BooleanLiteralExpr, arg: A);

	fn visit(&self, n: &BreakStmt, arg: A);

	fn visit(&self, n: &CastExpr, arg: A);

	fn visit(&self, n: &CatchClause, arg: A);

	fn visit(&self, n: &CharLiteralExpr, arg: A);

	fn visit(&self, n: &ClassExpr, arg: A);

	fn visit(&self, n: &ClassOrInterfaceDeclaration, arg: A);

	fn visit(&self, n: &ClassOrInterfaceType, arg: A);

	fn visit(&self, n: &CompilationUnit, arg: A);

	fn visit(&self, n: &ConditionalExpr, arg: A);

	fn visit(&self, n: &ConstructorDeclaration, arg: A);

	fn visit(&self, n: &ContinueStmt, arg: A);

	fn visit(&self, n: &DoStmt, arg: A);

	fn visit(&self, n: &DoubleLiteralExpr, arg: A);

	fn visit(&self, n: &EmptyStmt, arg: A);

	fn visit(&self, n: &EnclosedExpr, arg: A);

	fn visit(&self, n: &EnumConstantDeclaration, arg: A);

	fn visit(&self, n: &EnumDeclaration, arg: A);

	fn visit(&self, n: &ExplicitConstructorInvocationStmt, arg: A);

	fn visit(&self, n: &ExpressionStmt, arg: A);

	fn visit(&self, n: &FieldAccessExpr, arg: A);

	fn visit(&self, n: &FieldDeclaration, arg: A);

	fn visit(&self, n: &ForStmt, arg: A);

	fn visit(&self, n: &ForEachStmt, arg: A);

	fn visit(&self, n: &IfStmt, arg: A);

	fn visit(&self, n: &ImportDeclaration, arg: A);

	fn visit(&self, n: &InitializerDeclaration, arg: A);

	fn visit(&self, n: &InstanceOfExpr, arg: A);

	fn visit(&self, n: &IntegerLiteralExpr, arg: A);

	fn visit(&self, n: &IntersectionType, arg: A);

	fn visit(&self, n: &TraditionalJavadocComment, arg: A);

	fn visit(&self, n: &LabeledStmt, arg: A);

	fn visit(&self, n: &LambdaExpr, arg: A);

	fn visit(&self, n: &LineComment, arg: A);

	fn visit(&self, n: &LocalClassDeclarationStmt, arg: A);

	fn visit(&self, n: &LocalRecordDeclarationStmt, arg: A);

	fn visit(&self, n: &LongLiteralExpr, arg: A);

	fn visit(&self, n: &MarkerAnnotationExpr, arg: A);

	fn visit(&self, n: &MemberValuePair, arg: A);

	fn visit(&self, n: &MethodCallExpr, arg: A);

	fn visit(&self, n: &MethodDeclaration, arg: A);

	fn visit(&self, n: &MethodReferenceExpr, arg: A);

	fn visit(&self, n: &NameExpr, arg: A);

	fn visit(&self, n: &Name, arg: A);

	fn visit(&self, n: &NormalAnnotationExpr, arg: A);

	fn visit(&self, n: &NullLiteralExpr, arg: A);

	fn visit(&self, n: &ObjectCreationExpr, arg: A);

	fn visit(&self, n: &PackageDeclaration, arg: A);

	fn visit(&self, n: &Parameter, arg: A);

	fn visit(&self, n: &PrimitiveType, arg: A);

	fn visit(&self, n: &RecordDeclaration, arg: A);

	fn visit(&self, n: &CompactConstructorDeclaration, arg: A);

	fn visit(&self, n: &ReturnStmt, arg: A);

	fn visit(&self, n: &SimpleName, arg: A);

	fn visit(&self, n: &SingleMemberAnnotationExpr, arg: A);

	fn visit(&self, n: &StringLiteralExpr, arg: A);

	fn visit(&self, n: &SuperExpr, arg: A);

	fn visit(&self, n: &SwitchEntry, arg: A);

	fn visit(&self, n: &SwitchStmt, arg: A);

	fn visit(&self, n: &SynchronizedStmt, arg: A);

	fn visit(&self, n: &ThisExpr, arg: A);

	fn visit(&self, n: &ThrowStmt, arg: A);

	fn visit(&self, n: &TryStmt, arg: A);

	fn visit(&self, n: &TypeExpr, arg: A);

	fn visit(&self, n: &TypeParameter, arg: A);

	fn visit(&self, n: &UnaryExpr, arg: A);

	fn visit(&self, n: &UnionType, arg: A);

	fn visit(&self, n: &UnknownType, arg: A);

	fn visit(&self, n: &VariableDeclarationExpr, arg: A);

	fn visit(&self, n: &VariableDeclarator, arg: A);

	fn visit(&self, n: &VoidType, arg: A);

	fn visit(&self, n: &WhileStmt, arg: A);

	fn visit(&self, n: &WildcardType, arg: A);

	fn visit(&self, n: &ModuleDeclaration, arg: A);

	fn visit(&self, n: &ModuleRequiresDirective, arg: A);

	fn visit(&self, n: &ModuleExportsDirective, arg: A);

	fn visit(&self, n: &ModuleProvidesDirective, arg: A);

	fn visit(&self, n: &ModuleUsesDirective, arg: A);

	fn visit(&self, n: &ModuleOpensDirective, arg: A);

	fn visit(&self, n: &UnparsableStmt, arg: A);

	fn visit(&self, n: &ReceiverParameter, arg: A);

	fn visit(&self, n: &VarType, arg: A);

	fn visit(&self, n: &Modifier, arg: A);

	fn visit(&self, switch_expr: &SwitchExpr, arg: A);

	fn visit(&self, n: &TextBlockLiteralExpr, arg: A);

	fn visit(&self, yield_stmt: &YieldStmt, arg: A);

	fn visit(&self, n: &TypePatternExpr, arg: A);

	fn visit(&self, n: &RecordPatternExpr, arg: A);

	fn visit(&self, n: &MatchAllPatternExpr, arg: A);

	fn visit(&self, n: &MarkdownComment, arg: A);
}