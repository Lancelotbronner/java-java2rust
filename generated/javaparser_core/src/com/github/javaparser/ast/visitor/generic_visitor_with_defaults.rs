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

/// A visitor that has a return value (R), and has default methods that are used when a specific visit method is not
/// overridden.
pub struct GenericVisitorWithDefaults<R, A>;

impl<R, A> GenericVisitorWithDefaults {
	/// This will be called by every node visit method that is not overridden.
	pub fn default_action(&self, n: &Node, arg: A) -> R {
		unimplemented!();
	}

	/// This will be called by the NodeList visit method when it is not overridden.
	pub fn default_action(&self, n: &NodeList, arg: A) -> R {
		unimplemented!();
	}

	pub fn visit(&self, n: &AnnotationDeclaration, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &AnnotationMemberDeclaration, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ArrayAccessExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ArrayCreationExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ArrayInitializerExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &AssertStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &AssignExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &BinaryExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &BlockStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &BooleanLiteralExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &BreakStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &CastExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &CatchClause, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &CharLiteralExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ClassExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ClassOrInterfaceDeclaration, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ClassOrInterfaceType, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &CompilationUnit, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ConditionalExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ConstructorDeclaration, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ContinueStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &DoStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &DoubleLiteralExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &EmptyStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &EnclosedExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &EnumConstantDeclaration, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &EnumDeclaration, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ExplicitConstructorInvocationStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ExpressionStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &FieldAccessExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &FieldDeclaration, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ForEachStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ForStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &IfStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &InitializerDeclaration, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &InstanceOfExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &IntegerLiteralExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &TraditionalJavadocComment, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &LabeledStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &LongLiteralExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &MarkerAnnotationExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &MemberValuePair, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &MethodCallExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &MethodDeclaration, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &NameExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &NormalAnnotationExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &NullLiteralExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ObjectCreationExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &PackageDeclaration, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &Parameter, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &PrimitiveType, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &Name, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &SimpleName, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ArrayType, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ArrayCreationLevel, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &IntersectionType, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &UnionType, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ReturnStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &SingleMemberAnnotationExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &StringLiteralExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &SuperExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &SwitchEntry, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &SwitchStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &SynchronizedStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ThisExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ThrowStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &TryStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &LocalClassDeclarationStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &LocalRecordDeclarationStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &TypeParameter, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &UnaryExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &UnknownType, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &VariableDeclarationExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &VariableDeclarator, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &VoidType, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &WhileStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &WildcardType, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &LambdaExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &MethodReferenceExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &TypeExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ImportDeclaration, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &BlockComment, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &LineComment, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &NodeList, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ModuleDeclaration, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ModuleRequiresDirective, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ModuleExportsDirective, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ModuleProvidesDirective, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ModuleUsesDirective, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ModuleOpensDirective, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &UnparsableStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &ReceiverParameter, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &VarType, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &Modifier, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &SwitchExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &YieldStmt, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &TextBlockLiteralExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &TypePatternExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &RecordDeclaration, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &CompactConstructorDeclaration, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &RecordPatternExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &MatchAllPatternExpr, arg: A) -> R {
		return self.default_action(n, arg);
	}

	pub fn visit(&self, n: &MarkdownComment, arg: A) -> R {
		return self.default_action(n, arg);
	}
}

impl<R, A> GenericVisitor for GenericVisitorWithDefaults<R, A> {}