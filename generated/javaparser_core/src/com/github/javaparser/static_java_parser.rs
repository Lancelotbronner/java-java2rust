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
use crate::com::github::javaparser::quality::not_null::NotNull;
use crate::com::github::javaparser::quality::preconditions::Preconditions;
use java::io::*;
use java::nio::charset::Charset;
use java::nio::file::Path;

/// A simpler, static API than {@link JavaParser}.
pub struct StaticJavaParser;

impl StaticJavaParser {
	/// Get the configuration for the parse... methods. Deprecated method.
	/// @deprecated use {@link #getParserConfiguration()} instead
	pub fn get_configuration() -> ParserConfiguration {
		return StaticJavaParser::get_parser_configuration();
	}

	/// Get the configuration for the parse... methods.
	pub fn get_parser_configuration() -> ParserConfiguration {
		return crate::com::github::javaparser::static_java_parser::localConfiguration.get();
	}

	/// Set the configuration for the static parse... methods.
	/// This is a STATIC field, so modifying it will directly change how all static parse... methods work!
	pub fn set_configuration(configuration: &ParserConfiguration) /* thrown(java.lang.IllegalArgumentException) */ {
		Preconditions::check_not_null(configuration, "Parameter configuration can't be null.")?;
		crate::com::github::javaparser::static_java_parser::localConfiguration.set(configuration);
	}

	/// Parses the Java code contained in the {@link InputStream} and returns a
	/// {@link CompilationUnit} that represents it.
	/// @param in {@link InputStream} containing Java source code. It will be closed after parsing.
	/// @param encoding encoding of the source code
	/// @return CompilationUnit representing the Java source code
	/// @throws ParseProblemException if the source code has parser errors
	/// @deprecated set the encoding in the {@link ParserConfiguration}
	pub fn parse(r#in: &InputStream, encoding: &Charset) -> CompilationUnit {
		Preconditions::check_not_null(r#in, "Parameter in can't be null.")?;
		Preconditions::check_not_null(encoding, "Parameter encoding can't be null.")?;
		return StaticJavaParser::handle_result(&StaticJavaParser::new_parser().parse(r#in, encoding)?)?;
	}

	/// Parses the Java code contained in the {@link InputStream} and returns a
	/// {@link CompilationUnit} that represents it.<br>
	/// @param in {@link InputStream} containing Java source code. It will be closed after parsing.
	/// @return CompilationUnit representing the Java source code
	/// @throws ParseProblemException if the source code has parser errors
	pub fn parse(r#in: &InputStream) -> CompilationUnit {
		Preconditions::check_not_null(r#in, "Parameter in can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse(r#in)?;
	}

	/// Parses the Java code contained in a {@link File} and returns a
	/// {@link CompilationUnit} that represents it.
	/// @param file {@link File} containing Java source code. It will be closed after parsing.
	/// @param encoding encoding of the source code
	/// @return CompilationUnit representing the Java source code
	/// @throws ParseProblemException if the source code has parser errors
	/// @throws FileNotFoundException the file was not found
	/// @deprecated set the encoding in the {@link ParserConfiguration}
	pub fn parse(file: &File, encoding: &Charset) -> CompilationUnit {
		Preconditions::check_not_null(file, "Parameter file can't be null.")?;
		Preconditions::check_not_null(encoding, "Parameter encoding can't be null.")?;
		return StaticJavaParser::handle_result(&StaticJavaParser::new_parser().parse(file, encoding)?)?;
	}

	/// Parses the Java code contained in a {@link File} and returns a
	/// {@link CompilationUnit} that represents it.<br>
	/// @param file {@link File} containing Java source code. It will be closed after parsing.
	/// @return CompilationUnit representing the Java source code
	/// @throws ParseProblemException if the source code has parser errors
	/// @throws FileNotFoundException the file was not found
	pub fn parse(file: &File) -> CompilationUnit {
		Preconditions::check_not_null(file, "Parameter file can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse(file)?;
	}

	/// Parses the Java code contained in a file and returns a
	/// {@link CompilationUnit} that represents it.
	/// @param path path to a file containing Java source code
	/// @param encoding encoding of the source code
	/// @return CompilationUnit representing the Java source code
	/// @throws IOException the path could not be accessed
	/// @throws ParseProblemException if the source code has parser errors
	/// @deprecated set the encoding in the {@link ParserConfiguration}
	pub fn parse(path: &Path, encoding: &Charset) -> CompilationUnit {
		Preconditions::check_not_null(path, "Parameter path can't be null.")?;
		Preconditions::check_not_null(encoding, "Parameter encoding can't be null.")?;
		return StaticJavaParser::handle_result(&StaticJavaParser::new_parser().parse(path, encoding)?)?;
	}

	/// Parses the Java code contained in a file and returns a
	/// {@link CompilationUnit} that represents it.<br>
	/// @param path path to a file containing Java source code
	/// @return CompilationUnit representing the Java source code
	/// @throws ParseProblemException if the source code has parser errors
	/// @throws IOException the path could not be accessed
	pub fn parse(path: &Path) -> CompilationUnit {
		Preconditions::check_not_null(path, "Parameter path can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse(path)?;
	}

	/// Parses the Java code contained in a resource and returns a
	/// {@link CompilationUnit} that represents it.<br>
	/// @param path path to a resource containing Java source code. As resource is accessed through a class loader, a
	/// leading "/" is not allowed in pathToResource
	/// @return CompilationUnit representing the Java source code
	/// @throws ParseProblemException if the source code has parser errors
	/// @throws IOException the path could not be accessed
	pub fn parse_resource(path: &String) -> CompilationUnit {
		Preconditions::check_not_null(path, "Parameter path can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_resource(path)?;
	}

	/// Parses the Java code contained in a resource and returns a
	/// {@link CompilationUnit} that represents it.<br>
	/// @param path path to a resource containing Java source code. As resource is accessed through a class loader, a
	/// leading "/" is not allowed in pathToResource
	/// @param encoding encoding of the source code
	/// @return CompilationUnit representing the Java source code
	/// @throws ParseProblemException if the source code has parser errors
	/// @throws IOException the path could not be accessed
	/// @deprecated set the encoding in the {@link ParserConfiguration}
	pub fn parse_resource(path: &String, encoding: &Charset) -> CompilationUnit {
		Preconditions::check_not_null(path, "Parameter path can't be null.")?;
		Preconditions::check_not_null(encoding, "Parameter encoding can't be null.")?;
		return StaticJavaParser::handle_result(&StaticJavaParser::new_parser().parse_resource(path, encoding)?)?;
	}

	/// Parses the Java code contained in a resource and returns a
	/// {@link CompilationUnit} that represents it.<br>
	/// @param classLoader the classLoader that is asked to load the resource
	/// @param path path to a resource containing Java source code. As resource is accessed through a class loader, a
	/// leading "/" is not allowed in pathToResource
	/// @return CompilationUnit representing the Java source code
	/// @throws ParseProblemException if the source code has parser errors
	/// @throws IOException the path could not be accessed
	/// @deprecated set the encoding in the {@link ParserConfiguration}
	pub fn parse_resource(class_loader: &ClassLoader, path: &String, encoding: &Charset) -> CompilationUnit {
		Preconditions::check_not_null(class_loader, "Parameter classLoader can't be null.")?;
		Preconditions::check_not_null(path, "Parameter path can't be null.")?;
		Preconditions::check_not_null(encoding, "Parameter encoding can't be null.")?;
		return StaticJavaParser::handle_result(&StaticJavaParser::new_parser().parse_resource(class_loader, path, encoding)?)?;
	}

	/// Parses Java code from a Reader and returns a
	/// {@link CompilationUnit} that represents it.<br>
	/// @param reader the reader containing Java source code. It will be closed after parsing.
	/// @return CompilationUnit representing the Java source code
	/// @throws ParseProblemException if the source code has parser errors
	pub fn parse(reader: &Reader) -> CompilationUnit {
		Preconditions::check_not_null(reader, "Parameter reader can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse(reader)?;
	}

	/// Parses the Java code contained in code and returns a
	/// {@link CompilationUnit} that represents it.
	/// @param code Java source code
	/// @return CompilationUnit representing the Java source code
	/// @throws ParseProblemException if the source code has parser errors
	pub fn parse(code: &String) -> CompilationUnit {
		Preconditions::check_not_null(code, "Parameter code can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse(code)?;
	}

	/// Parses the Java block contained in a {@link String} and returns a
	/// {@link BlockStmt} that represents it.
	/// @param blockStatement {@link String} containing Java block code
	/// @return BlockStmt representing the Java block
	/// @throws ParseProblemException if the source code has parser errors
	pub fn parse_block(block_statement: &String) -> BlockStmt {
		Preconditions::check_not_null(block_statement, "Parameter blockStatement can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_block(block_statement)?;
	}

	/// Parses the Java statement contained in a {@link String} and returns a
	/// {@link Statement} that represents it.
	/// @param statement {@link String} containing Java statement code
	/// @return Statement representing the Java statement
	/// @throws ParseProblemException if the source code has parser errors
	pub fn parse_statement(statement: &String) -> Statement {
		Preconditions::check_not_null(statement, "Parameter statement can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_statement(statement)?;
	}

	/// Parses the Java import contained in a {@link String} and returns a
	/// {@link ImportDeclaration} that represents it.
	/// @param importDeclaration {@link String} containing Java import code
	/// @return ImportDeclaration representing the Java import declaration
	/// @throws ParseProblemException if the source code has parser errors
	pub fn parse_import(import_declaration: &String) -> ImportDeclaration {
		Preconditions::check_not_null(import_declaration, "Parameter importDeclaration can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_import(import_declaration)?;
	}

	/// Parses the Java expression contained in a {@link String} and returns a
	/// {@link Expression} that represents it.
	/// @param expression {@link String} containing Java expression
	/// @return Expression representing the Java expression
	/// @throws ParseProblemException if the source code has parser errors
	pub fn parse_expression<T>(expression: &String) -> T {
		Preconditions::check_not_null(expression, "Parameter expression can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_expression(expression)?;
	}

	/// Parses the Java annotation contained in a {@link String} and returns a
	/// {@link AnnotationExpr} that represents it.
	/// @param annotation {@link String} containing Java annotation
	/// @return AnnotationExpr representing the Java annotation
	/// @throws ParseProblemException if the source code has parser errors
	pub fn parse_annotation(annotation: &String) -> AnnotationExpr {
		Preconditions::check_not_null(annotation, "Parameter annotation can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_annotation(annotation)?;
	}

	/// Parses the Java annotation body declaration(e.g fields or methods) contained in a
	/// {@link String} and returns a {@link BodyDeclaration} that represents it.
	/// @param body {@link String} containing Java body declaration
	/// @return BodyDeclaration representing the Java annotation
	/// @throws ParseProblemException if the source code has parser errors
	pub fn parse_annotation_body_declaration(body: &String) -> BodyDeclaration {
		Preconditions::check_not_null(body, "Parameter body can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_annotation_body_declaration(body)?;
	}

	/// Parses a Java class or interface body declaration(e.g fields or methods) and returns a
	/// {@link BodyDeclaration} that represents it.
	/// @param body the body of a class or interface
	/// @return BodyDeclaration representing the Java interface body
	/// @throws ParseProblemException if the source code has parser errors
	pub fn parse_body_declaration(body: &String) -> BodyDeclaration {
		Preconditions::check_not_null(body, "Parameter body can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_body_declaration(body)?;
	}

	/// Parses a Java class or interface type name and returns a {@link ClassOrInterfaceType} that represents it.
	/// @param type the type name like a.b.c.X or Y
	/// @return ClassOrInterfaceType representing the type
	/// @throws ParseProblemException if the source code has parser errors
	pub fn parse_class_or_interface_type(r#type: &String) -> ClassOrInterfaceType {
		Preconditions::check_not_null(r#type, "Parameter type can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_class_or_interface_type(r#type)?;
	}

	/// Parses a Java type name and returns a {@link Type} that represents it.
	/// @param type the type name like a.b.c.X, Y, or int
	/// @return ClassOrInterfaceType representing the type
	/// @throws ParseProblemException if the source code has parser errors
	pub fn parse_type(r#type: &String) -> Type {
		Preconditions::check_not_null(r#type, "Parameter type can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_type(r#type)?;
	}

	/// Parses a variable declaration expression and returns a {@link VariableDeclarationExpr}
	/// that represents it.
	/// @param declaration a variable declaration like {@code int x=2;}
	/// @return VariableDeclarationExpr representing the type
	/// @throws ParseProblemException if the source code has parser errors
	pub fn parse_variable_declaration_expr(declaration: &String) -> VariableDeclarationExpr {
		Preconditions::check_not_null(declaration, "Parameter declaration can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_variable_declaration_expr(declaration)?;
	}

	/// Parses the content of a JavadocComment and returns a {@link Javadoc} that
	/// represents it.
	/// @param content a variable declaration like {@code content of my javadoc\n * second line\n * third line}
	/// @return Javadoc representing the content of the comment
	/// @throws ParseProblemException if the source code has parser errors
	pub fn parse_javadoc(content: &String, is_markdown_comment: bool) -> Javadoc {
		Preconditions::check_not_null(content, "Parameter content can't be null.")?;
		return JavadocParser::parse(content, is_markdown_comment)?;
	}

	/// Parses the this(...) and super(...) statements that may occur at the start of a constructor.
	/// @param statement a statement like super("hello");
	/// @return the AST for the statement.
	/// @throws ParseProblemException if the source code has parser errors
	pub fn parse_explicit_constructor_invocation_stmt(statement: &String) -> ExplicitConstructorInvocationStmt {
		Preconditions::check_not_null(statement, "Parameter statement can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_explicit_constructor_invocation_stmt(statement)?;
	}

	/// Parses a qualified name (one that can have "."s in it) and returns it as a Name.
	/// @param qualifiedName a name like "com.laamella.parameter_source"
	/// @return the AST for the name
	/// @throws ParseProblemException if the source code has parser errors
	pub fn parse_name(qualified_name: &String) -> Name {
		Preconditions::check_not_null(qualified_name, "Parameter qualifiedName can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_name(qualified_name)?;
	}

	/// Parses a simple name (one that can NOT have "."s in it) and returns it as a SimpleName.
	/// @param name a name like "parameter_source"
	/// @return the AST for the name
	/// @throws ParseProblemException if the source code has parser errors
	pub fn parse_simple_name(name: &String) -> SimpleName {
		Preconditions::check_not_null(name, "Parameter name can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_simple_name(name)?;
	}

	/// Parses a single parameter (a type and a name) and returns it as a Parameter.
	/// @param parameter a parameter like "int[] x"
	/// @return the AST for the parameter
	/// @throws ParseProblemException if the source code has parser errors
	pub fn parse_parameter(parameter: &String) -> Parameter {
		Preconditions::check_not_null(parameter, "Parameter parameter can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_parameter(parameter)?;
	}

	/// Parses a package declaration and returns it as a PackageDeclaration.
	/// @param packageDeclaration a declaration like "package com.microsoft.java;"
	/// @return the AST for the parameter
	/// @throws ParseProblemException if the source code has parser errors
	pub fn parse_package_declaration(package_declaration: &String) -> PackageDeclaration {
		Preconditions::check_not_null(package_declaration, "Parameter packageDeclaration can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_package_declaration(package_declaration)?;
	}

	/// Parses a type declaration and returns it as a TypeDeclaration.
	/// @param typeDeclaration a declaration like "class X {}"
	/// @return the AST for the type declaration
	/// @throws ParseProblemException if the source code has parser errors
	pub fn parse_type_declaration(type_declaration: &String) -> TypeDeclaration {
		Preconditions::check_not_null(type_declaration, "Parameter typeDeclaration can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_type_declaration(type_declaration)?;
	}

	/// Parses a module declaration and returns it as a ModuleDeclaration.
	/// @param moduleDeclaration a declaration like "module X {}"
	/// @return the AST for the module declaration
	/// @throws ParseProblemException if the source code has parser errors
	/// @see ModuleDeclaration
	pub fn parse_module_declaration(module_declaration: &String) -> ModuleDeclaration {
		Preconditions::check_not_null(module_declaration, "Parameter moduleDeclaration can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_module_declaration(module_declaration)?;
	}

	/// Parses a module directive and returns it as a ModuleDirective.
	/// @param moduleDirective a directive like "opens C;"
	/// @return the AST for the module directive
	/// @throws ParseProblemException if the source code has parser errors
	/// @see ModuleDirective
	pub fn parse_module_directive(module_directive: &String) -> ModuleDirective {
		Preconditions::check_not_null(module_directive, "Parameter moduleDirective can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_module_directive(module_directive)?;
	}

	/// Parses a type parameter and returns it as a TypeParameter
	/// @param typeParameter a parameter like "T extends Serializable"
	/// @return the AST for the type parameter
	/// @throws ParseProblemException if the source code has parser errors
	pub fn parse_type_parameter(type_parameter: &String) -> TypeParameter {
		Preconditions::check_not_null(type_parameter, "Parameter typeParameter can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_type_parameter(type_parameter)?;
	}

	/// Parses a method declaration and returns it as a MethodDeclaration.
	/// @param methodDeclaration a method declaration like "void foo() {}"
	/// @return the AST for the method declaration
	/// @throws ParseProblemException if the source code has parser errors
	/// @see MethodDeclaration
	pub fn parse_method_declaration(method_declaration: &String) -> MethodDeclaration {
		Preconditions::check_not_null(method_declaration, "Parameter methodDeclaration can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_method_declaration(method_declaration)?;
	}

	/// Parses an array initializer expression and returns it as ArrayInitializerExpr.
	/// @param arrayInitializerExpr an array initializer like "{1,2,3}"
	/// @return the AST for the array initializer expression
	/// @throws ParseProblemException if the source code has parser errors
	/// @see ArrayInitializerExpr
	pub fn parse_array_initializer_expr(array_initializer_expr: &String) -> ArrayInitializerExpr {
		Preconditions::check_not_null(array_initializer_expr, "Parameter arrayInitializerExpr can't be null.")?;
		return StaticJavaParser::new_parser_adapted().parse_array_initializer_expr(array_initializer_expr)?;
	}

	// Private methods
	fn new_parser() -> JavaParser {
		return JavaParser::new(&StaticJavaParser::get_parser_configuration());
	}

	fn new_parser_adapted() -> JavaParserAdapter {
		return JavaParserAdapter::new(&StaticJavaParser::new_parser());
	}

	fn handle_result<T>(result: &ParseResult) -> T {
		if result.is_successful() {
			return result.get_result().get();
		}
		return Err(ParseProblemException::new(&result.get_problems()));
	}

	fn new() -> StaticJavaParser {
		StaticJavaParser
	}
}

static localConfiguration: ThreadLocal = ThreadLocal::withInitial(ParserConfiguration::new);