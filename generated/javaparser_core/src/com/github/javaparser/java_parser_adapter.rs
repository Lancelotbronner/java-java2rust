use crate::com::github::javaparser::*;
use java::lang::*;
use crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use crate::com::github::javaparser::ast::import_declaration::ImportDeclaration;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::package_declaration::PackageDeclaration;
use crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration;
use crate::com::github::javaparser::ast::body::method_declaration::MethodDeclaration;
use crate::com::github::javaparser::ast::body::parameter::Parameter;
use crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration;
use crate::com::github::javaparser::ast::expr::*;
use crate::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration;
use crate::com::github::javaparser::ast::modules::module_directive::ModuleDirective;
use crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt;
use crate::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt;
use crate::com::github::javaparser::ast::stmt::statement::Statement;
use crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use crate::com::github::javaparser::ast::r#type::r#type::Type;
use crate::com::github::javaparser::ast::r#type::type_parameter::TypeParameter;
use crate::com::github::javaparser::javadoc::javadoc::Javadoc;
use java::io::*;
use java::nio::file::Path;
use java::util::Objects;

pub struct JavaParserAdapter {
	parser: JavaParser,
}

impl JavaParserAdapter {
	/// Wraps the {@link JavaParser}.
	/// @param parser The java parser to be used.
	/// @return The created QuickJavaParser.
	pub fn of(parser: &JavaParser) -> JavaParserAdapter {
		return JavaParserAdapter::new(parser);
	}

	pub fn new(parser: &JavaParser) -> JavaParserAdapter {
		let mut self_ = JavaParserAdapter {
			parser: null,
		};

		self_.parser = Objects::requireNonNull(parser, "A non-null parser should be provided.");
		self_
	}

	pub fn get_parser(&self) -> JavaParser {
		return self.parser;
	}

	/// Helper function to handle the result in a simpler way.
	/// @param result The result to be handled.
	/// @param <T> The return type.
	/// @return The parsed value.
	fn handle_result<T>(&self, result: &ParseResult) -> T {
		if result.is_successful() {
			return result.get_result().orElse(null);
		}
		return Err(ParseProblemException::new(&result.get_problems()));
	}

	pub fn get_parser_configuration(&self) -> ParserConfiguration {
		return self.parser.get_parser_configuration();
	}

	pub fn parse(&self, r#in: &InputStream) -> CompilationUnit {
		return self.handle_result(&self.get_parser().parse(r#in)?)?;
	}

	pub fn parse(&self, file: &File) -> CompilationUnit {
		return self.handle_result(&self.get_parser().parse(file)?)?;
	}

	pub fn parse(&self, path: &Path) -> CompilationUnit {
		return self.handle_result(&self.get_parser().parse(path)?)?;
	}

	pub fn parse(&self, reader: &Reader) -> CompilationUnit {
		return self.handle_result(&self.get_parser().parse(reader)?)?;
	}

	pub fn parse(&self, code: &String) -> CompilationUnit {
		return self.handle_result(&self.get_parser().parse(code)?)?;
	}

	pub fn parse_resource(&self, path: &String) -> CompilationUnit {
		return self.handle_result(&self.get_parser().parse_resource(path)?)?;
	}

	pub fn parse_block(&self, block_statement: &String) -> BlockStmt {
		return self.handle_result(&self.get_parser().parse_block(block_statement)?)?;
	}

	pub fn parse_statement(&self, statement: &String) -> Statement {
		return self.handle_result(&self.get_parser().parse_statement(statement)?)?;
	}

	pub fn parse_import(&self, import_declaration: &String) -> ImportDeclaration {
		return self.handle_result(&self.get_parser().parse_import(import_declaration)?)?;
	}

	pub fn parse_expression<T>(&self, expression: &String) -> T {
		return self.handle_result(&self.get_parser().parse_expression(expression)?)?;
	}

	pub fn parse_annotation(&self, annotation: &String) -> AnnotationExpr {
		return self.handle_result(&self.get_parser().parse_annotation(annotation)?)?;
	}

	pub fn parse_annotation_body_declaration(&self, body: &String) -> BodyDeclaration {
		return self.handle_result(&self.get_parser().parse_annotation_body_declaration(body)?)?;
	}

	pub fn parse_body_declaration(&self, body: &String) -> BodyDeclaration {
		return self.handle_result(&self.get_parser().parse_body_declaration(body)?)?;
	}

	pub fn parse_class_or_interface_type(&self, r#type: &String) -> ClassOrInterfaceType {
		return self.handle_result(&self.get_parser().parse_class_or_interface_type(r#type)?)?;
	}

	pub fn parse_type(&self, r#type: &String) -> Type {
		return self.handle_result(&self.get_parser().parse_type(r#type)?)?;
	}

	pub fn parse_variable_declaration_expr(&self, declaration: &String) -> VariableDeclarationExpr {
		return self.handle_result(&self.get_parser().parse_variable_declaration_expr(declaration)?)?;
	}

	pub fn parse_javadoc(&self, content: &String, is_markdown_comment: bool) -> Javadoc {
		return JavadocParser::parse(content, is_markdown_comment)?;
	}

	pub fn parse_explicit_constructor_invocation_stmt(&self, statement: &String) -> ExplicitConstructorInvocationStmt {
		return self.handle_result(&self.get_parser().parse_explicit_constructor_invocation_stmt(statement)?)?;
	}

	pub fn parse_name(&self, qualified_name: &String) -> Name {
		return self.handle_result(&self.get_parser().parse_name(qualified_name)?)?;
	}

	pub fn parse_simple_name(&self, name: &String) -> SimpleName {
		return self.handle_result(&self.get_parser().parse_simple_name(name)?)?;
	}

	pub fn parse_parameter(&self, parameter: &String) -> Parameter {
		return self.handle_result(&self.get_parser().parse_parameter(parameter)?)?;
	}

	pub fn parse_package_declaration(&self, package_declaration: &String) -> PackageDeclaration {
		return self.handle_result(&self.get_parser().parse_package_declaration(package_declaration)?)?;
	}

	pub fn parse_type_declaration(&self, type_declaration: &String) -> TypeDeclaration {
		return self.handle_result(&self.get_parser().parse_type_declaration(type_declaration)?)?;
	}

	pub fn parse_module_declaration(&self, module_declaration: &String) -> ModuleDeclaration {
		return self.handle_result(&self.get_parser().parse_module_declaration(module_declaration)?)?;
	}

	pub fn parse_module_directive(&self, module_directive: &String) -> ModuleDirective {
		return self.handle_result(&self.get_parser().parse_module_directive(module_directive)?)?;
	}

	pub fn parse_type_parameter(&self, type_parameter: &String) -> TypeParameter {
		return self.handle_result(&self.get_parser().parse_type_parameter(type_parameter)?)?;
	}

	pub fn parse_method_declaration(&self, method_declaration: &String) -> MethodDeclaration {
		return self.handle_result(&self.get_parser().parse_method_declaration(method_declaration)?)?;
	}

	pub fn parse_array_initializer_expr(&self, array_initializer_expr: &String) -> ArrayInitializerExpr {
		return self.handle_result(&self.get_parser().parse_array_initializer_expr(array_initializer_expr)?)?;
	}
}