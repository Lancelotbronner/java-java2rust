use javaparser_core::com::github::javaparser::ast;
use javaparser_core::com::github::javaparser::ast::body;
use javaparser_core::com::github::javaparser::ast::comments::block_comment::BlockComment;
use javaparser_core::com::github::javaparser::ast::comments::line_comment::LineComment;
use javaparser_core::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment;
use javaparser_core::com::github::javaparser::ast::comments::traditional_javadoc_comment::TraditionalJavadocComment;
use javaparser_core::com::github::javaparser::ast::expr;
use javaparser_core::com::github::javaparser::ast::modules;
use javaparser_core::com::github::javaparser::ast::stmt;
use javaparser_core::com::github::javaparser::ast::r#type;
use javaparser_core::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor;
use javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType;

pub struct DefaultVisitorAdapter;

impl DefaultVisitorAdapter {
	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::compilation_unit::CompilationUnit, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::package_declaration::PackageDeclaration, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::r#type::type_parameter::TypeParameter, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::comments::line_comment::LineComment, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::comments::block_comment::BlockComment, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::enum_constant_declaration::EnumConstantDeclaration, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::annotation_member_declaration::AnnotationMemberDeclaration, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::field_declaration::FieldDeclaration, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::method_declaration::MethodDeclaration, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::parameter::Parameter, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::comments::traditional_javadoc_comment::TraditionalJavadocComment, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::r#type::primitive_type::PrimitiveType, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::r#type::array_type::ArrayType, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::array_creation_level::ArrayCreationLevel, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::r#type::intersection_type::IntersectionType, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::r#type::union_type::UnionType, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::r#type::void_type::VoidType, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::r#type::wildcard_type::WildcardType, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::r#type::unknown_type::UnknownType, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::array_access_expr::ArrayAccessExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::array_creation_expr::ArrayCreationExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::array_initializer_expr::ArrayInitializerExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::assign_expr::AssignExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::binary_expr::BinaryExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::cast_expr::CastExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::class_expr::ClassExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::conditional_expr::ConditionalExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::enclosed_expr::EnclosedExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::field_access_expr::FieldAccessExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::instance_of_expr::InstanceOfExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::record_pattern_expr::RecordPatternExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::match_all_pattern_expr::MatchAllPatternExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::string_literal_expr::StringLiteralExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::integer_literal_expr::IntegerLiteralExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::long_literal_expr::LongLiteralExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::char_literal_expr::CharLiteralExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::double_literal_expr::DoubleLiteralExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::boolean_literal_expr::BooleanLiteralExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::null_literal_expr::NullLiteralExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::method_call_expr::MethodCallExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::name_expr::NameExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::object_creation_expr::ObjectCreationExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::this_expr::ThisExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::super_expr::SuperExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::unary_expr::UnaryExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::marker_annotation_expr::MarkerAnnotationExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::single_member_annotation_expr::SingleMemberAnnotationExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::normal_annotation_expr::NormalAnnotationExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::member_value_pair::MemberValuePair, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::local_class_declaration_stmt::LocalClassDeclarationStmt, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::local_record_declaration_stmt::LocalRecordDeclarationStmt, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::assert_stmt::AssertStmt, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::block_stmt::BlockStmt, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::labeled_stmt::LabeledStmt, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::empty_stmt::EmptyStmt, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::expression_stmt::ExpressionStmt, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::switch_stmt::SwitchStmt, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::break_stmt::BreakStmt, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::return_stmt::ReturnStmt, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::if_stmt::IfStmt, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::while_stmt::WhileStmt, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::continue_stmt::ContinueStmt, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::do_stmt::DoStmt, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::for_each_stmt::ForEachStmt, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::for_stmt::ForStmt, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::throw_stmt::ThrowStmt, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::synchronized_stmt::SynchronizedStmt, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::try_stmt::TryStmt, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::catch_clause::CatchClause, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::lambda_expr::LambdaExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::method_reference_expr::MethodReferenceExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::type_expr::TypeExpr, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::node_list::NodeList, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::name::Name, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::simple_name::SimpleName, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::import_declaration::ImportDeclaration, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration, arg: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::modules::module_requires_directive::ModuleRequiresDirective, arg: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::modules::module_exports_directive::ModuleExportsDirective, arg: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::modules::module_provides_directive::ModuleProvidesDirective, arg: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::modules::module_uses_directive::ModuleUsesDirective, arg: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::modules::module_opens_directive::ModuleOpensDirective, arg: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::unparsable_stmt::UnparsableStmt, arg: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::receiver_parameter::ReceiverParameter, arg: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::r#type::var_type::VarType, arg: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::modifier::Modifier, arg: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::switch_expr::SwitchExpr, arg: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::stmt::yield_stmt::YieldStmt, arg: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::expr::text_block_literal_expr::TextBlockLiteralExpr, arg: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::record_declaration::RecordDeclaration, arg: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}

	pub fn visit(&self, node: &javaparser_core::com::github::javaparser::ast::body::compact_constructor_declaration::CompactConstructorDeclaration, a_boolean: &java::lang::Boolean) -> javaparser_core::com::github::javaparser::resolution::types::resolved_type::ResolvedType {
		return Err(UnsupportedOperationException::new(&node.getClass().getCanonicalName()));
	}
}

impl crate::com::github::javaparser::ast::visitor::generic_visitor::GenericVisitor for DefaultVisitorAdapter {}