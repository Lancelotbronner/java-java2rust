use crate::com::github::javaparser::ast;
use crate::com::github::javaparser::ast::body;
use crate::com::github::javaparser::ast::comments::block_comment::BlockComment;
use crate::com::github::javaparser::ast::comments::line_comment::LineComment;
use crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment;
use crate::com::github::javaparser::ast::comments::traditional_javadoc_comment::TraditionalJavadocComment;
use crate::com::github::javaparser::ast::expr;
use crate::com::github::javaparser::ast::modules;
use crate::com::github::javaparser::ast::stmt;
use crate::com::github::javaparser::ast::r#type;

/// A visitor that calculates deep node equality by comparing all properties and child nodes of the node.
/// @author Julio Vilmar Gesser
pub struct ObjectIdentityEqualsVisitor;

impl ObjectIdentityEqualsVisitor {
	pub fn equals(n: &crate::com::github::javaparser::ast::node::Node, n2: &crate::com::github::javaparser::ast::node::Node) -> bool {
		return n.accept(crate::com::github::javaparser::ast::visitor::object_identity_equals_visitor::SINGLETON, n2);
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::compilation_unit::CompilationUnit, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::package_declaration::PackageDeclaration, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::r#type::type_parameter::TypeParameter, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::comments::line_comment::LineComment, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::comments::block_comment::BlockComment, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::enum_constant_declaration::EnumConstantDeclaration, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::annotation_member_declaration::AnnotationMemberDeclaration, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::method_declaration::MethodDeclaration, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::parameter::Parameter, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::comments::traditional_javadoc_comment::TraditionalJavadocComment, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::r#type::primitive_type::PrimitiveType, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::r#type::array_type::ArrayType, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::array_creation_level::ArrayCreationLevel, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::r#type::intersection_type::IntersectionType, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::r#type::union_type::UnionType, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::r#type::void_type::VoidType, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::r#type::unknown_type::UnknownType, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::array_creation_expr::ArrayCreationExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::array_initializer_expr::ArrayInitializerExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::assign_expr::AssignExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::cast_expr::CastExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::class_expr::ClassExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::conditional_expr::ConditionalExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::enclosed_expr::EnclosedExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::field_access_expr::FieldAccessExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::instance_of_expr::InstanceOfExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::string_literal_expr::StringLiteralExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::long_literal_expr::LongLiteralExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::char_literal_expr::CharLiteralExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::boolean_literal_expr::BooleanLiteralExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::null_literal_expr::NullLiteralExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name_expr::NameExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::name::Name, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::simple_name::SimpleName, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::this_expr::ThisExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::super_expr::SuperExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::unary_expr::UnaryExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::marker_annotation_expr::MarkerAnnotationExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::single_member_annotation_expr::SingleMemberAnnotationExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::normal_annotation_expr::NormalAnnotationExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::member_value_pair::MemberValuePair, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::local_class_declaration_stmt::LocalClassDeclarationStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::local_record_declaration_stmt::LocalRecordDeclarationStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::assert_stmt::AssertStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::labeled_stmt::LabeledStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::empty_stmt::EmptyStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::expression_stmt::ExpressionStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::switch_stmt::SwitchStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::return_stmt::ReturnStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::if_stmt::IfStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::while_stmt::WhileStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::continue_stmt::ContinueStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::do_stmt::DoStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::for_each_stmt::ForEachStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::for_stmt::ForStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::throw_stmt::ThrowStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::synchronized_stmt::SynchronizedStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::try_stmt::TryStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::catch_clause::CatchClause, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::method_reference_expr::MethodReferenceExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::type_expr::TypeExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::import_declaration::ImportDeclaration, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::node_list::NodeList, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::modules::module_requires_directive::ModuleRequiresDirective, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::modules::module_exports_directive::ModuleExportsDirective, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::modules::module_provides_directive::ModuleProvidesDirective, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::modules::module_uses_directive::ModuleUsesDirective, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::modules::module_opens_directive::ModuleOpensDirective, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::unparsable_stmt::UnparsableStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::receiver_parameter::ReceiverParameter, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::r#type::var_type::VarType, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::modifier::Modifier, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::switch_expr::SwitchExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::stmt::yield_stmt::YieldStmt, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::text_block_literal_expr::TextBlockLiteralExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::body::compact_constructor_declaration::CompactConstructorDeclaration, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::record_pattern_expr::RecordPatternExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::expr::match_all_pattern_expr::MatchAllPatternExpr, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}

	pub fn visit(&self, n: &crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment, arg: &crate::com::github::javaparser::ast::visitor::visitable::Visitable) -> java::lang::Boolean {
		return n == arg;
	}
}

impl crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor for ObjectIdentityEqualsVisitor {}

static SINGLETON: crate::com::github::javaparser::ast::visitor::object_identity_equals_visitor::ObjectIdentityEqualsVisitor = ObjectIdentityEqualsVisitor::new();