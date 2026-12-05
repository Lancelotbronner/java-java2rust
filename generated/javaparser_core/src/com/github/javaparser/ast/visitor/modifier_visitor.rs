use crate::com::github::javaparser::ast::visitor::*;
use crate::com::github::javaparser::utils::utils::Utils::removeElementByObjectIdentity;
use crate::com::github::javaparser::utils::utils::Utils::replaceElementByObjectIdentity;
use crate::com::github::javaparser::ast::*;
use crate::com::github::javaparser::ast::body::*;
use crate::com::github::javaparser::ast::comments::block_comment::BlockComment;
use crate::com::github::javaparser::ast::comments::comment::Comment;
use crate::com::github::javaparser::ast::comments::line_comment::LineComment;
use crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment;
use crate::com::github::javaparser::ast::comments::traditional_javadoc_comment::TraditionalJavadocComment;
use crate::com::github::javaparser::ast::expr::*;
use crate::com::github::javaparser::ast::modules::*;
use crate::com::github::javaparser::ast::stmt::*;
use crate::com::github::javaparser::ast::r#type::*;
use crate::com::github::javaparser::utils::pair::Pair;
use java::util::ArrayList;
use java::util::List;
use java::util::Optional;

/// This visitor can be used to save time when some specific nodes needs
/// to be changed. To do that just extend this class and override the methods
/// from the nodes who needs to be changed, returning the changed node.
/// Returning null will remove the node.
/// <p>
/// If a node is removed that was required in its parent node,
/// the parent node will be removed too.
/// @author Julio Vilmar Gesser
pub struct ModifierVisitor<A>;

impl<A> ModifierVisitor {
	pub fn visit(&self, n: &AnnotationDeclaration, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let modifiers: NodeList<Modifier> = self.modify_list(&n.get_modifiers(), arg);
		let members: NodeList<BodyDeclaration<?>> = self.modify_list(&n.get_members(), arg);
		let name: SimpleName = n.get_name().accept(self, arg) as SimpleName;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null {
			unimplemented!();
		}
		n.set_annotations(annotations)?;
		n.set_modifiers(modifiers)?;
		n.set_members(members)?;
		n.set_name(name)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &AnnotationMemberDeclaration, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let modifiers: NodeList<Modifier> = self.modify_list(&n.get_modifiers(), arg);
		let default_value: Expression = n.get_default_value().map(|s| s.accept(self, arg) as Expression).orElse(null);
		let name: SimpleName = n.get_name().accept(self, arg) as SimpleName;
		let r#type: Type = n.get_type().accept(self, arg) as Type;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null || r#type == null {
			unimplemented!();
		}
		n.set_annotations(annotations)?;
		n.set_modifiers(modifiers)?;
		n.set_default_value(default_value);
		n.set_name(name)?;
		n.set_type(r#type)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ArrayAccessExpr, arg: A) -> Visitable {
		let index: Expression = n.get_index().accept(self, arg) as Expression;
		let name: Expression = n.get_name().accept(self, arg) as Expression;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if index == null || name == null {
			unimplemented!();
		}
		n.set_index(index)?;
		n.set_name(name)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ArrayCreationExpr, arg: A) -> Visitable {
		let element_type: Type = n.get_element_type().accept(self, arg) as Type;
		let initializer: ArrayInitializerExpr = n.get_initializer().map(|s| s.accept(self, arg) as ArrayInitializerExpr).orElse(null);
		let levels: NodeList<ArrayCreationLevel> = self.modify_list(&n.get_levels(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if element_type == null || levels.is_empty() {
			unimplemented!();
		}
		n.set_element_type(element_type)?;
		n.set_initializer(initializer);
		n.set_levels(levels)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ArrayInitializerExpr, arg: A) -> Visitable {
		let values: NodeList<Expression> = self.modify_list(&n.get_values(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_values(values)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &AssertStmt, arg: A) -> Visitable {
		let check: Expression = n.get_check().accept(self, arg) as Expression;
		let message: Expression = n.get_message().map(|s| s.accept(self, arg) as Expression).orElse(null);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if check == null {
			unimplemented!();
		}
		n.set_check(check)?;
		n.set_message(message);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &AssignExpr, arg: A) -> Visitable {
		let target: Expression = n.get_target().accept(self, arg) as Expression;
		let value: Expression = n.get_value().accept(self, arg) as Expression;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if target == null || value == null {
			unimplemented!();
		}
		n.set_target(target)?;
		n.set_value(value)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &BinaryExpr, arg: A) -> Visitable {
		let left: Expression = n.get_left().accept(self, arg) as Expression;
		let right: Expression = n.get_right().accept(self, arg) as Expression;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if left == null {
			return right;
		}
		if right == null {
			return left;
		}
		n.set_left(left)?;
		n.set_right(right)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &BlockStmt, arg: A) -> Visitable {
		let statements: NodeList<Statement> = self.modify_list(&n.get_statements(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_statements(statements)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &BooleanLiteralExpr, arg: A) -> Visitable {
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &BreakStmt, arg: A) -> Visitable {
		let label: SimpleName = n.get_label().map(|s| s.accept(self, arg) as SimpleName).orElse(null);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_label(label);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &CastExpr, arg: A) -> Visitable {
		let expression: Expression = n.get_expression().accept(self, arg) as Expression;
		let r#type: Type = n.get_type().accept(self, arg) as Type;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if expression == null || r#type == null {
			unimplemented!();
		}
		n.set_expression(expression)?;
		n.set_type(r#type)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &CatchClause, arg: A) -> Visitable {
		let body: BlockStmt = n.get_body().accept(self, arg) as BlockStmt;
		let parameter: Parameter = n.get_parameter().accept(self, arg) as Parameter;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if body == null || parameter == null {
			unimplemented!();
		}
		n.set_body(body)?;
		n.set_parameter(parameter)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &CharLiteralExpr, arg: A) -> Visitable {
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ClassExpr, arg: A) -> Visitable {
		let r#type: Type = n.get_type().accept(self, arg) as Type;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if r#type == null {
			unimplemented!();
		}
		n.set_type(r#type)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ClassOrInterfaceDeclaration, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let modifiers: NodeList<Modifier> = self.modify_list(&n.get_modifiers(), arg);
		let extended_types: NodeList<ClassOrInterfaceType> = self.modify_list(&n.get_extended_types(), arg);
		let implemented_types: NodeList<ClassOrInterfaceType> = self.modify_list(&n.get_implemented_types(), arg);
		let permitted_types: NodeList<ClassOrInterfaceType> = self.modify_list(&n.get_permitted_types(), arg);
		let type_parameters: NodeList<TypeParameter> = self.modify_list(&n.get_type_parameters(), arg);
		let members: NodeList<BodyDeclaration<?>> = self.modify_list(&n.get_members(), arg);
		let name: SimpleName = n.get_name().accept(self, arg) as SimpleName;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null {
			unimplemented!();
		}
		n.set_annotations(annotations)?;
		n.set_modifiers(modifiers)?;
		n.set_extended_types(extended_types)?;
		n.set_implemented_types(implemented_types)?;
		n.set_permitted_types(permitted_types)?;
		n.set_type_parameters(type_parameters)?;
		n.set_members(members)?;
		n.set_name(name)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &RecordDeclaration, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let modifiers: NodeList<Modifier> = self.modify_list(&n.get_modifiers(), arg);
		let implemented_types: NodeList<ClassOrInterfaceType> = self.modify_list(&n.get_implemented_types(), arg);
		let parameters: NodeList<Parameter> = self.modify_list(&n.get_parameters(), arg);
		let receiver_parameter: ReceiverParameter = n.get_receiver_parameter().map(|s| s.accept(self, arg) as ReceiverParameter).orElse(null);
		let type_parameters: NodeList<TypeParameter> = self.modify_list(&n.get_type_parameters(), arg);
		let members: NodeList<BodyDeclaration<?>> = self.modify_list(&n.get_members(), arg);
		let name: SimpleName = n.get_name().accept(self, arg) as SimpleName;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null {
			unimplemented!();
		}
		n.set_annotations(annotations)?;
		n.set_modifiers(modifiers)?;
		n.set_implemented_types(implemented_types)?;
		n.set_parameters(parameters)?;
		n.set_receiver_parameter(receiver_parameter);
		n.set_type_parameters(type_parameters)?;
		n.set_members(members)?;
		n.set_name(name)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ClassOrInterfaceType, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let name: SimpleName = n.get_name().accept(self, arg) as SimpleName;
		let scope: ClassOrInterfaceType = n.get_scope().map(|s| s.accept(self, arg) as ClassOrInterfaceType).orElse(null);
		let type_arguments: NodeList<Type> = self.modify_list(&n.get_type_arguments(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null {
			unimplemented!();
		}
		n.set_annotations(annotations);
		n.set_name(name)?;
		n.set_scope(scope);
		n.set_type_arguments(type_arguments);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &CompilationUnit, arg: A) -> Visitable {
		let imports: NodeList<ImportDeclaration> = self.modify_list(&n.get_imports(), arg);
		let module: ModuleDeclaration = n.get_module().map(|s| s.accept(self, arg) as ModuleDeclaration).orElse(null);
		let package_declaration: PackageDeclaration = n.get_package_declaration().map(|s| s.accept(self, arg) as PackageDeclaration).orElse(null);
		let types: NodeList<TypeDeclaration<?>> = self.modify_list(&n.get_types(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_imports(imports)?;
		n.set_module(module);
		n.set_package_declaration(package_declaration);
		n.set_types(types)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ConditionalExpr, arg: A) -> Visitable {
		let condition: Expression = n.get_condition().accept(self, arg) as Expression;
		let else_expr: Expression = n.get_else_expr().accept(self, arg) as Expression;
		let then_expr: Expression = n.get_then_expr().accept(self, arg) as Expression;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if condition == null || else_expr == null || then_expr == null {
			unimplemented!();
		}
		n.set_condition(condition)?;
		n.set_else_expr(else_expr)?;
		n.set_then_expr(then_expr)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ConstructorDeclaration, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let modifiers: NodeList<Modifier> = self.modify_list(&n.get_modifiers(), arg);
		let body: BlockStmt = n.get_body().accept(self, arg) as BlockStmt;
		let name: SimpleName = n.get_name().accept(self, arg) as SimpleName;
		let parameters: NodeList<Parameter> = self.modify_list(&n.get_parameters(), arg);
		let receiver_parameter: ReceiverParameter = n.get_receiver_parameter().map(|s| s.accept(self, arg) as ReceiverParameter).orElse(null);
		let thrown_exceptions: NodeList<ReferenceType> = self.modify_list(&n.get_thrown_exceptions(), arg);
		let type_parameters: NodeList<TypeParameter> = self.modify_list(&n.get_type_parameters(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if body == null || name == null {
			unimplemented!();
		}
		n.set_annotations(annotations)?;
		n.set_modifiers(modifiers)?;
		n.set_body(body)?;
		n.set_name(name)?;
		n.set_parameters(parameters)?;
		n.set_receiver_parameter(receiver_parameter);
		n.set_thrown_exceptions(thrown_exceptions)?;
		n.set_type_parameters(type_parameters)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &CompactConstructorDeclaration, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let modifiers: NodeList<Modifier> = self.modify_list(&n.get_modifiers(), arg);
		let body: BlockStmt = n.get_body().accept(self, arg) as BlockStmt;
		let name: SimpleName = n.get_name().accept(self, arg) as SimpleName;
		let thrown_exceptions: NodeList<ReferenceType> = self.modify_list(&n.get_thrown_exceptions(), arg);
		let type_parameters: NodeList<TypeParameter> = self.modify_list(&n.get_type_parameters(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if body == null || name == null {
			unimplemented!();
		}
		n.set_annotations(annotations)?;
		n.set_modifiers(modifiers)?;
		n.set_body(body)?;
		n.set_name(name)?;
		n.set_thrown_exceptions(thrown_exceptions)?;
		n.set_type_parameters(type_parameters)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ContinueStmt, arg: A) -> Visitable {
		let label: SimpleName = n.get_label().map(|s| s.accept(self, arg) as SimpleName).orElse(null);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_label(label);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &DoStmt, arg: A) -> Visitable {
		let body: Statement = n.get_body().accept(self, arg) as Statement;
		let condition: Expression = n.get_condition().accept(self, arg) as Expression;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if body == null || condition == null {
			unimplemented!();
		}
		n.set_body(body)?;
		n.set_condition(condition)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &DoubleLiteralExpr, arg: A) -> Visitable {
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &EmptyStmt, arg: A) -> Visitable {
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &EnclosedExpr, arg: A) -> Visitable {
		let inner: Expression = n.get_inner().accept(self, arg) as Expression;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if inner == null {
			unimplemented!();
		}
		n.set_inner(inner)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &EnumConstantDeclaration, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let arguments: NodeList<Expression> = self.modify_list(&n.get_arguments(), arg);
		let class_body: NodeList<BodyDeclaration<?>> = self.modify_list(&n.get_class_body(), arg);
		let name: SimpleName = n.get_name().accept(self, arg) as SimpleName;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null {
			unimplemented!();
		}
		n.set_annotations(annotations)?;
		n.set_arguments(arguments)?;
		n.set_class_body(class_body)?;
		n.set_name(name)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &EnumDeclaration, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let modifiers: NodeList<Modifier> = self.modify_list(&n.get_modifiers(), arg);
		let entries: NodeList<EnumConstantDeclaration> = self.modify_list(&n.get_entries(), arg);
		let implemented_types: NodeList<ClassOrInterfaceType> = self.modify_list(&n.get_implemented_types(), arg);
		let members: NodeList<BodyDeclaration<?>> = self.modify_list(&n.get_members(), arg);
		let name: SimpleName = n.get_name().accept(self, arg) as SimpleName;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null {
			unimplemented!();
		}
		n.set_annotations(annotations)?;
		n.set_modifiers(modifiers)?;
		n.set_entries(entries)?;
		n.set_implemented_types(implemented_types)?;
		n.set_members(members)?;
		n.set_name(name)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ExplicitConstructorInvocationStmt, arg: A) -> Visitable {
		let arguments: NodeList<Expression> = self.modify_list(&n.get_arguments(), arg);
		let expression: Expression = n.get_expression().map(|s| s.accept(self, arg) as Expression).orElse(null);
		let type_arguments: NodeList<Type> = self.modify_list(&n.get_type_arguments(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_arguments(arguments)?;
		n.set_expression(expression);
		n.set_type_arguments(type_arguments);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ExpressionStmt, arg: A) -> Visitable {
		let expression: Expression = n.get_expression().accept(self, arg) as Expression;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if expression == null {
			unimplemented!();
		}
		n.set_expression(expression)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &FieldAccessExpr, arg: A) -> Visitable {
		let name: SimpleName = n.get_name().accept(self, arg) as SimpleName;
		let scope: Expression = n.get_scope().accept(self, arg) as Expression;
		let type_arguments: NodeList<Type> = self.modify_list(&n.get_type_arguments(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null || scope == null {
			unimplemented!();
		}
		n.set_name(name)?;
		n.set_scope(scope)?;
		n.set_type_arguments(type_arguments);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &FieldDeclaration, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let modifiers: NodeList<Modifier> = self.modify_list(&n.get_modifiers(), arg);
		let variables: NodeList<VariableDeclarator> = self.modify_list(&n.get_variables(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if variables.is_empty() {
			unimplemented!();
		}
		n.set_annotations(annotations)?;
		n.set_modifiers(modifiers)?;
		n.set_variables(variables)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ForEachStmt, arg: A) -> Visitable {
		let body: Statement = n.get_body().accept(self, arg) as Statement;
		let iterable: Expression = n.get_iterable().accept(self, arg) as Expression;
		let variable: VariableDeclarationExpr = n.get_variable().accept(self, arg) as VariableDeclarationExpr;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if body == null || iterable == null || variable == null {
			unimplemented!();
		}
		n.set_body(body)?;
		n.set_iterable(iterable)?;
		n.set_variable(variable)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ForStmt, arg: A) -> Visitable {
		let body: Statement = n.get_body().accept(self, arg) as Statement;
		let compare: Expression = n.get_compare().map(|s| s.accept(self, arg) as Expression).orElse(null);
		let initialization: NodeList<Expression> = self.modify_list(&n.get_initialization(), arg);
		let update: NodeList<Expression> = self.modify_list(&n.get_update(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if body == null {
			unimplemented!();
		}
		n.set_body(body)?;
		n.set_compare(compare);
		n.set_initialization(initialization)?;
		n.set_update(update)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &IfStmt, arg: A) -> Visitable {
		let condition: Expression = n.get_condition().accept(self, arg) as Expression;
		let else_stmt: Statement = n.get_else_stmt().map(|s| s.accept(self, arg) as Statement).orElse(null);
		let then_stmt: Statement = n.get_then_stmt().accept(self, arg) as Statement;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if condition == null || then_stmt == null {
			unimplemented!();
		}
		n.set_condition(condition)?;
		n.set_else_stmt(else_stmt);
		n.set_then_stmt(then_stmt)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &InitializerDeclaration, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let body: BlockStmt = n.get_body().accept(self, arg) as BlockStmt;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if body == null {
			unimplemented!();
		}
		n.set_annotations(annotations)?;
		n.set_body(body)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &InstanceOfExpr, arg: A) -> Visitable {
		let expression: Expression = n.get_expression().accept(self, arg) as Expression;
		let pattern: PatternExpr = n.get_pattern().map(|s| s.accept(self, arg) as PatternExpr).orElse(null);
		let r#type: ReferenceType = n.get_type().accept(self, arg) as ReferenceType;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if expression == null || r#type == null {
			unimplemented!();
		}
		n.set_expression(expression)?;
		n.set_pattern(pattern);
		n.set_type(r#type)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &IntegerLiteralExpr, arg: A) -> Visitable {
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &TraditionalJavadocComment, arg: A) -> Visitable {
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &LabeledStmt, arg: A) -> Visitable {
		let label: SimpleName = n.get_label().accept(self, arg) as SimpleName;
		let statement: Statement = n.get_statement().accept(self, arg) as Statement;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if label == null || statement == null {
			unimplemented!();
		}
		n.set_label(label)?;
		n.set_statement(statement)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &LongLiteralExpr, arg: A) -> Visitable {
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &MarkerAnnotationExpr, arg: A) -> Visitable {
		let name: Name = n.get_name().accept(self, arg) as Name;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null {
			unimplemented!();
		}
		n.set_name(name)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &MemberValuePair, arg: A) -> Visitable {
		let name: SimpleName = n.get_name().accept(self, arg) as SimpleName;
		let value: Expression = n.get_value().accept(self, arg) as Expression;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null || value == null {
			unimplemented!();
		}
		n.set_name(name)?;
		n.set_value(value)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &MethodCallExpr, arg: A) -> Visitable {
		let arguments: NodeList<Expression> = self.modify_list(&n.get_arguments(), arg);
		let name: SimpleName = n.get_name().accept(self, arg) as SimpleName;
		let scope: Expression = n.get_scope().map(|s| s.accept(self, arg) as Expression).orElse(null);
		let type_arguments: NodeList<Type> = self.modify_list(&n.get_type_arguments(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null {
			unimplemented!();
		}
		n.set_arguments(arguments)?;
		n.set_name(name)?;
		n.set_scope(scope);
		n.set_type_arguments(type_arguments);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &MethodDeclaration, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let modifiers: NodeList<Modifier> = self.modify_list(&n.get_modifiers(), arg);
		let body: BlockStmt = n.get_body().map(|s| s.accept(self, arg) as BlockStmt).orElse(null);
		let r#type: Type = n.get_type().accept(self, arg) as Type;
		let name: SimpleName = n.get_name().accept(self, arg) as SimpleName;
		let parameters: NodeList<Parameter> = self.modify_list(&n.get_parameters(), arg);
		let receiver_parameter: ReceiverParameter = n.get_receiver_parameter().map(|s| s.accept(self, arg) as ReceiverParameter).orElse(null);
		let thrown_exceptions: NodeList<ReferenceType> = self.modify_list(&n.get_thrown_exceptions(), arg);
		let type_parameters: NodeList<TypeParameter> = self.modify_list(&n.get_type_parameters(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if r#type == null || name == null {
			unimplemented!();
		}
		n.set_annotations(annotations)?;
		n.set_modifiers(modifiers)?;
		n.set_body(body);
		n.set_type(r#type)?;
		n.set_name(name)?;
		n.set_parameters(parameters)?;
		n.set_receiver_parameter(receiver_parameter);
		n.set_thrown_exceptions(thrown_exceptions)?;
		n.set_type_parameters(type_parameters)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &NameExpr, arg: A) -> Visitable {
		let name: SimpleName = n.get_name().accept(self, arg) as SimpleName;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null {
			unimplemented!();
		}
		n.set_name(name)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &NormalAnnotationExpr, arg: A) -> Visitable {
		let pairs: NodeList<MemberValuePair> = self.modify_list(&n.get_pairs(), arg);
		let name: Name = n.get_name().accept(self, arg) as Name;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null {
			unimplemented!();
		}
		n.set_pairs(pairs)?;
		n.set_name(name)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &NullLiteralExpr, arg: A) -> Visitable {
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ObjectCreationExpr, arg: A) -> Visitable {
		let anonymous_class_body: NodeList<BodyDeclaration<?>> = self.modify_list(&n.get_anonymous_class_body(), arg);
		let arguments: NodeList<Expression> = self.modify_list(&n.get_arguments(), arg);
		let scope: Expression = n.get_scope().map(|s| s.accept(self, arg) as Expression).orElse(null);
		let r#type: ClassOrInterfaceType = n.get_type().accept(self, arg) as ClassOrInterfaceType;
		let type_arguments: NodeList<Type> = self.modify_list(&n.get_type_arguments(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if r#type == null {
			unimplemented!();
		}
		n.set_anonymous_class_body(anonymous_class_body);
		n.set_arguments(arguments)?;
		n.set_scope(scope);
		n.set_type(r#type)?;
		n.set_type_arguments(type_arguments);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &PackageDeclaration, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let name: Name = n.get_name().accept(self, arg) as Name;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null {
			unimplemented!();
		}
		n.set_annotations(annotations)?;
		n.set_name(name)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &Parameter, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let modifiers: NodeList<Modifier> = self.modify_list(&n.get_modifiers(), arg);
		let name: SimpleName = n.get_name().accept(self, arg) as SimpleName;
		let r#type: Type = n.get_type().accept(self, arg) as Type;
		let var_args_annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_var_args_annotations(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null || r#type == null {
			unimplemented!();
		}
		n.set_annotations(annotations)?;
		n.set_modifiers(modifiers)?;
		n.set_name(name)?;
		n.set_type(r#type)?;
		n.set_var_args_annotations(var_args_annotations)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &Name, arg: A) -> Visitable {
		let qualifier: Name = n.get_qualifier().map(|s| s.accept(self, arg) as Name).orElse(null);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_qualifier(qualifier);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &PrimitiveType, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_annotations(annotations);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &SimpleName, arg: A) -> Visitable {
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ArrayType, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let component_type: Type = n.get_component_type().accept(self, arg) as Type;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if component_type == null {
			unimplemented!();
		}
		n.set_annotations(annotations);
		n.set_component_type(component_type)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ArrayCreationLevel, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let dimension: Expression = n.get_dimension().map(|s| s.accept(self, arg) as Expression).orElse(null);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_annotations(annotations)?;
		n.set_dimension(dimension);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &IntersectionType, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let elements: NodeList<ReferenceType> = self.modify_list(&n.get_elements(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if elements.is_empty() {
			unimplemented!();
		}
		n.set_annotations(annotations);
		n.set_elements(elements)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &UnionType, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let elements: NodeList<ReferenceType> = self.modify_list(&n.get_elements(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if elements.is_empty() {
			unimplemented!();
		}
		n.set_annotations(annotations)?;
		n.set_elements(elements)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ReturnStmt, arg: A) -> Visitable {
		let expression: Expression = n.get_expression().map(|s| s.accept(self, arg) as Expression).orElse(null);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_expression(expression);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &SingleMemberAnnotationExpr, arg: A) -> Visitable {
		let member_value: Expression = n.get_member_value().accept(self, arg) as Expression;
		let name: Name = n.get_name().accept(self, arg) as Name;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if member_value == null || name == null {
			unimplemented!();
		}
		n.set_member_value(member_value)?;
		n.set_name(name)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &StringLiteralExpr, arg: A) -> Visitable {
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &SuperExpr, arg: A) -> Visitable {
		let type_name: Name = n.get_type_name().map(|s| s.accept(self, arg) as Name).orElse(null);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_type_name(type_name);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &SwitchEntry, arg: A) -> Visitable {
		let guard: Expression = n.get_guard().map(|s| s.accept(self, arg) as Expression).orElse(null);
		let labels: NodeList<Expression> = self.modify_list(&n.get_labels(), arg);
		let statements: NodeList<Statement> = self.modify_list(&n.get_statements(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_guard(guard);
		n.set_labels(labels)?;
		n.set_statements(statements)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &SwitchStmt, arg: A) -> Visitable {
		let entries: NodeList<SwitchEntry> = self.modify_list(&n.get_entries(), arg);
		let selector: Expression = n.get_selector().accept(self, arg) as Expression;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if selector == null {
			unimplemented!();
		}
		n.set_entries(entries)?;
		n.set_selector(selector)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &SynchronizedStmt, arg: A) -> Visitable {
		let body: BlockStmt = n.get_body().accept(self, arg) as BlockStmt;
		let expression: Expression = n.get_expression().accept(self, arg) as Expression;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if body == null || expression == null {
			unimplemented!();
		}
		n.set_body(body)?;
		n.set_expression(expression)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ThisExpr, arg: A) -> Visitable {
		let type_name: Name = n.get_type_name().map(|s| s.accept(self, arg) as Name).orElse(null);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_type_name(type_name);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ThrowStmt, arg: A) -> Visitable {
		let expression: Expression = n.get_expression().accept(self, arg) as Expression;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if expression == null {
			unimplemented!();
		}
		n.set_expression(expression)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &TryStmt, arg: A) -> Visitable {
		let catch_clauses: NodeList<CatchClause> = self.modify_list(&n.get_catch_clauses(), arg);
		let finally_block: BlockStmt = n.get_finally_block().map(|s| s.accept(self, arg) as BlockStmt).orElse(null);
		let resources: NodeList<Expression> = self.modify_list(&n.get_resources(), arg);
		let try_block: BlockStmt = n.get_try_block().accept(self, arg) as BlockStmt;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if try_block == null {
			unimplemented!();
		}
		n.set_catch_clauses(catch_clauses)?;
		n.set_finally_block(finally_block);
		n.set_resources(resources)?;
		n.set_try_block(try_block)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &LocalClassDeclarationStmt, arg: A) -> Visitable {
		let class_declaration: ClassOrInterfaceDeclaration = n.get_class_declaration().accept(self, arg) as ClassOrInterfaceDeclaration;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if class_declaration == null {
			unimplemented!();
		}
		n.set_class_declaration(class_declaration)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &LocalRecordDeclarationStmt, arg: A) -> Visitable {
		let record_declaration: RecordDeclaration = n.get_record_declaration().accept(self, arg) as RecordDeclaration;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if record_declaration == null {
			unimplemented!();
		}
		n.set_record_declaration(record_declaration)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &TypeParameter, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let name: SimpleName = n.get_name().accept(self, arg) as SimpleName;
		let type_bound: NodeList<ClassOrInterfaceType> = self.modify_list(&n.get_type_bound(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null {
			unimplemented!();
		}
		n.set_annotations(annotations)?;
		n.set_name(name)?;
		n.set_type_bound(type_bound)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &UnaryExpr, arg: A) -> Visitable {
		let expression: Expression = n.get_expression().accept(self, arg) as Expression;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if expression == null {
			unimplemented!();
		}
		n.set_expression(expression)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &UnknownType, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_annotations(annotations)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &VariableDeclarationExpr, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let modifiers: NodeList<Modifier> = self.modify_list(&n.get_modifiers(), arg);
		let variables: NodeList<VariableDeclarator> = self.modify_list(&n.get_variables(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if variables.is_empty() {
			unimplemented!();
		}
		n.set_annotations(annotations)?;
		n.set_modifiers(modifiers)?;
		n.set_variables(variables)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &VariableDeclarator, arg: A) -> Visitable {
		let initializer: Expression = n.get_initializer().map(|s| s.accept(self, arg) as Expression).orElse(null);
		let name: SimpleName = n.get_name().accept(self, arg) as SimpleName;
		let r#type: Type = n.get_type().accept(self, arg) as Type;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null || r#type == null {
			unimplemented!();
		}
		n.set_initializer(initializer);
		n.set_name(name)?;
		n.set_type(r#type)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &VoidType, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_annotations(annotations)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &WhileStmt, arg: A) -> Visitable {
		let body: Statement = n.get_body().accept(self, arg) as Statement;
		let condition: Expression = n.get_condition().accept(self, arg) as Expression;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if body == null || condition == null {
			unimplemented!();
		}
		n.set_body(body)?;
		n.set_condition(condition)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &WildcardType, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let extended_type: ReferenceType = n.get_extended_type().map(|s| s.accept(self, arg) as ReferenceType).orElse(null);
		let super_type: ReferenceType = n.get_super_type().map(|s| s.accept(self, arg) as ReferenceType).orElse(null);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_annotations(annotations)?;
		n.set_extended_type(extended_type);
		n.set_super_type(super_type);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &LambdaExpr, arg: A) -> Visitable {
		let body: Statement = n.get_body().accept(self, arg) as Statement;
		let parameters: NodeList<Parameter> = self.modify_list(&n.get_parameters(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if body == null {
			unimplemented!();
		}
		n.set_body(body)?;
		n.set_parameters(parameters)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &MethodReferenceExpr, arg: A) -> Visitable {
		let scope: Expression = n.get_scope().accept(self, arg) as Expression;
		let type_arguments: NodeList<Type> = self.modify_list(&n.get_type_arguments(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if scope == null {
			unimplemented!();
		}
		n.set_scope(scope)?;
		n.set_type_arguments(type_arguments);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &TypeExpr, arg: A) -> Visitable {
		let r#type: Type = n.get_type().accept(self, arg) as Type;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if r#type == null {
			unimplemented!();
		}
		n.set_type(r#type)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &NodeList, arg: A) -> Visitable {
		if n.is_empty() {
			return n;
		}
		/* final */ let change_list: List = ArrayList::new();
		/* final */ let list_copy: List = ArrayList::new(n);
		for node in list_copy {
			/* final */ let new_node: Node = node.accept(self, arg) as Node;
			change_list.add(Pair::new(node, new_node));
		}
		for change in change_list {
			if change.b == null {
				crate::com::github::javaparser::utils::utils::Utils::remove_element_by_object_identity(n, change.a);
			} else {
				crate::com::github::javaparser::utils::utils::Utils::replace_element_by_object_identity(n, change.a, change.b);
			}
		}
		return n;
	}

	pub fn visit(&self, n: &ImportDeclaration, arg: A) -> Node {
		let name: Name = n.get_name().accept(self, arg) as Name;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null {
			unimplemented!();
		}
		n.set_name(name)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &BlockComment, arg: A) -> Visitable {
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &LineComment, arg: A) -> Visitable {
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_comment(comment)?;
		return n;
	}

	fn modify_list<N>(&self, list: &NodeList, arg: A) -> NodeList {
		return list.accept(self, arg) as NodeList<N>;
	}

	fn modify_list<N>(&self, list: &Optional, arg: A) -> NodeList {
		return list.map(|ns| self.modify_list(ns, arg)).or_else(null);
	}

	pub fn visit(&self, n: &ModuleDeclaration, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let directives: NodeList<ModuleDirective> = self.modify_list(&n.get_directives(), arg);
		let name: Name = n.get_name().accept(self, arg) as Name;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null {
			unimplemented!();
		}
		n.set_annotations(annotations)?;
		n.set_directives(directives)?;
		n.set_name(name)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ModuleRequiresDirective, arg: A) -> Visitable {
		let modifiers: NodeList<Modifier> = self.modify_list(&n.get_modifiers(), arg);
		let name: Name = n.get_name().accept(self, arg) as Name;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null {
			unimplemented!();
		}
		n.set_modifiers(modifiers)?;
		n.set_name(name)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ModuleExportsDirective, arg: A) -> Visitable {
		let module_names: NodeList<Name> = self.modify_list(&n.get_module_names(), arg);
		let name: Name = n.get_name().accept(self, arg) as Name;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null {
			unimplemented!();
		}
		n.set_module_names(module_names)?;
		n.set_name(name)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ModuleProvidesDirective, arg: A) -> Visitable {
		let name: Name = n.get_name().accept(self, arg) as Name;
		let with: NodeList<Name> = self.modify_list(&n.get_with(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null {
			unimplemented!();
		}
		n.set_name(name)?;
		n.set_with(with)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ModuleUsesDirective, arg: A) -> Visitable {
		let name: Name = n.get_name().accept(self, arg) as Name;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null {
			unimplemented!();
		}
		n.set_name(name)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ModuleOpensDirective, arg: A) -> Visitable {
		let module_names: NodeList<Name> = self.modify_list(&n.get_module_names(), arg);
		let name: Name = n.get_name().accept(self, arg) as Name;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null {
			unimplemented!();
		}
		n.set_module_names(module_names)?;
		n.set_name(name)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &UnparsableStmt, arg: A) -> Visitable {
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &ReceiverParameter, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let name: Name = n.get_name().accept(self, arg) as Name;
		let r#type: Type = n.get_type().accept(self, arg) as Type;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null || r#type == null {
			unimplemented!();
		}
		n.set_annotations(annotations)?;
		n.set_name(name)?;
		n.set_type(r#type)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &VarType, arg: A) -> Visitable {
		let annotations: NodeList<AnnotationExpr> = self.modify_list(&n.get_annotations(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_annotations(annotations)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &Modifier, arg: A) -> Visitable {
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &SwitchExpr, arg: A) -> Visitable {
		let entries: NodeList<SwitchEntry> = self.modify_list(&n.get_entries(), arg);
		let selector: Expression = n.get_selector().accept(self, arg) as Expression;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if selector == null {
			unimplemented!();
		}
		n.set_entries(entries)?;
		n.set_selector(selector)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &YieldStmt, arg: A) -> Visitable {
		let expression: Expression = n.get_expression().accept(self, arg) as Expression;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if expression == null {
			unimplemented!();
		}
		n.set_expression(expression)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &TextBlockLiteralExpr, arg: A) -> Visitable {
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &TypePatternExpr, arg: A) -> Visitable {
		let modifiers: NodeList<Modifier> = self.modify_list(&n.get_modifiers(), arg);
		let name: SimpleName = n.get_name().accept(self, arg) as SimpleName;
		let r#type: Type = n.get_type().accept(self, arg) as Type;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if name == null || r#type == null {
			unimplemented!();
		}
		n.set_modifiers(modifiers)?;
		n.set_name(name)?;
		n.set_type(r#type)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &RecordPatternExpr, arg: A) -> Visitable {
		let modifiers: NodeList<Modifier> = self.modify_list(&n.get_modifiers(), arg);
		let pattern_list: NodeList<ComponentPatternExpr> = self.modify_list(&n.get_pattern_list(), arg);
		let r#type: Type = n.get_type().accept(self, arg) as Type;
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		if r#type == null {
			unimplemented!();
		}
		n.set_modifiers(modifiers)?;
		n.set_pattern_list(pattern_list)?;
		n.set_type(r#type)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &MatchAllPatternExpr, arg: A) -> Visitable {
		let modifiers: NodeList<Modifier> = self.modify_list(&n.get_modifiers(), arg);
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_modifiers(modifiers)?;
		n.set_comment(comment)?;
		return n;
	}

	pub fn visit(&self, n: &MarkdownComment, arg: A) -> Visitable {
		let comment: Comment = n.get_comment().map(|s| s.accept(self, arg) as Comment).orElse(null);
		n.set_comment(comment)?;
		return n;
	}
}

impl<A> GenericVisitor for ModifierVisitor<A> {}