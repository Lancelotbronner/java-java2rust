use crate::com::github::javaparser::parse_start::ParseStart::*;
use crate::com::github::javaparser::problem::Problem::PROBLEM_BY_BEGIN_POSITION;
use crate::com::github::javaparser::providers::Providers::provider;
use crate::com::github::javaparser::providers::Providers::resourceProvider;
use crate::com::github::javaparser::utils::utils::Utils::assertNotNull;
use java::util::stream::Collectors::toList;
use crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use crate::com::github::javaparser::ast::import_declaration::ImportDeclaration;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::package_declaration::PackageDeclaration;
use crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration;
use crate::com::github::javaparser::ast::body::method_declaration::MethodDeclaration;
use crate::com::github::javaparser::ast::body::parameter::Parameter;
use crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration;
use crate::com::github::javaparser::ast::expr;
use crate::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration;
use crate::com::github::javaparser::ast::modules::module_directive::ModuleDirective;
use crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt;
use crate::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt;
use crate::com::github::javaparser::ast::stmt::statement::Statement;
use crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
use crate::com::github::javaparser::ast::r#type::r#type::Type;
use crate::com::github::javaparser::ast::r#type::type_parameter::TypeParameter;
use java::io;
use java::nio::charset::Charset;
use java::nio::file::Path;
use java::util::List;
use java::util::function::Supplier;

/// Parse Java source code and creates Abstract Syntax Trees.
/// @author Júlio Vilmar Gesser
/// @see StaticJavaParser
pub struct JavaParser {
	configuration: crate::com::github::javaparser::parser_configuration::ParserConfiguration,
	ast_parser: crate::com::github::javaparser::generated_java_parser::GeneratedJavaParser,
}

impl JavaParser {
	pub fn new() -> crate::com::github::javaparser::java_parser::JavaParser {
		let mut self_ = JavaParser::new(ParserConfiguration::new());
		self_
	}

	pub fn new(configuration: &crate::com::github::javaparser::parser_configuration::ParserConfiguration) -> crate::com::github::javaparser::java_parser::JavaParser {
		let mut self_ = JavaParser {
			configuration: null,
			ast_parser: null,
		};

		self_.configuration = configuration;
		self_
	}

	/// @return The configuration for this parser.
	pub fn get_parser_configuration(&self) -> crate::com::github::javaparser::parser_configuration::ParserConfiguration {
		return self.configuration;
	}

	fn get_parser_for_provider(&mut self, provider: &crate::com::github::javaparser::provider::Provider) -> crate::com::github::javaparser::generated_java_parser::GeneratedJavaParser {
		if self.ast_parser == null {
			self.ast_parser = GeneratedJavaParser::new(provider);
		} else {
			self.ast_parser.reset(provider);
		}
		self.ast_parser.set_tab_size(&self.configuration.get_tab_size());
		self.ast_parser.set_store_tokens(&self.configuration.is_store_tokens());
		let language_level: LanguageLevel = self.configuration.get_language_level();
		if language_level != null {
			if language_level.is_yield_supported() {
				self.ast_parser.set_yield_supported();
			}
		}
		return self.ast_parser;
	}

	/// Parses source code.
	/// It takes the source code from a Provider.
	/// The start indicates what can be found in the source code (compilation unit, block, import...)
	/// @param start refer to the constants in ParseStart to see what can be parsed.
	/// @param provider refer to Providers to see how you can read source. The provider will be closed after parsing.
	/// @param <N> the subclass of Node that is the result of parsing in the start.
	/// @return the parse result, a collection of encountered problems, and some extra data.
	pub fn parse<N>(&mut self, start: &crate::com::github::javaparser::parse_start::ParseStart, provider: &mut crate::com::github::javaparser::provider::Provider) -> crate::com::github::javaparser::parse_result::ParseResult {
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(start)?;
		crate::com::github::javaparser::utils::utils::Utils::assert_not_null(provider)?;
		let processors: List = self.configuration.get_processors().stream().map(Supplier::get).collect(&java::util::stream::Collectors::toList());
		for processor in processors {
			provider = processor.pre_process(provider);
		}
		/* final */ let parser: GeneratedJavaParser = self.get_parser_for_provider(provider);
		let r0 = 'try0: {
			let result_node: N = start.parse(parser);
			let result: ParseResult<N> = ParseResult::new(result_node, parser.problems, &parser.get_comments_collection());
			for processor in processors {
				processor.post_process(result, self.configuration);
			}
			result.get_problems().sort(crate::com::github::javaparser::problem::PROBLEM_BY_BEGIN_POSITION);
			return result;
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<Exception>(e) => {
				/* final */ let message: String = if e.getMessage() == null { "Unknown error" } else { e.getMessage() };
				parser.problems.add(Problem::new(message, null, e));
				return ParseResult::new(null, parser.problems, &parser.get_comments_collection());
			},
			Err(_) => {
				return ParseResult::new(null, parser.problems, &parser.get_comments_collection());
			},
			Ok(_) => {
				return result;
			}
		}
		let r1 = 'try1: {
			provider.close();
			break 'try1 Ok(());
		};
		match r1 {
			Err(e) if java::lang::instance_of::<IOException>(e) => {// Since we're done parsing and have our result, we don't care about any errors.
			},
			Err(_) => (),
			Ok(_) => (),
		}

	}

	/// Parses the Java code contained in the {@link InputStream} and returns a
	/// {@link CompilationUnit} that represents it.
	/// @param in {@link InputStream} containing Java source code. It will be closed after parsing.
	/// @param encoding encoding of the source code
	/// @return CompilationUnit representing the Java source code
	pub fn parse(&mut self, r#in: &java::io::InputStream, encoding: &java::nio::charset::Charset) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(COMPILATION_UNIT, &crate::com::github::javaparser::providers::Providers::provider(r#in, encoding)?);
	}

	/// Parses the Java code contained in the {@link InputStream} and returns a
	/// {@link CompilationUnit} that represents it.<br>
	/// @param in {@link InputStream} containing Java source code. It will be closed after parsing.
	/// @return CompilationUnit representing the Java source code
	pub fn parse(&mut self, r#in: &java::io::InputStream) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(r#in, &self.configuration.get_character_encoding());
	}

	/// Parses the Java code contained in a {@link File} and returns a
	/// {@link CompilationUnit} that represents it.
	/// @param file {@link File} containing Java source code. It will be closed after parsing.
	/// @param encoding encoding of the source code
	/// @return CompilationUnit representing the Java source code
	/// @throws FileNotFoundException the file was not found
	/// @deprecated set the encoding in the {@link ParserConfiguration}
	pub fn parse(&mut self, file: &java::io::File, encoding: &java::nio::charset::Charset) -> crate::com::github::javaparser::parse_result::ParseResult {
		let result: ParseResult<CompilationUnit> = self.parse(COMPILATION_UNIT, &crate::com::github::javaparser::providers::Providers::provider(file, encoding));
		result.get_result().ifPresent(|cu| cu.set_storage(&file.toPath(), encoding));
		return result;
	}

	/// Parses the Java code contained in a {@link File} and returns a
	/// {@link CompilationUnit} that represents it.<br>
	/// @param file {@link File} containing Java source code. It will be closed after parsing.
	/// @return CompilationUnit representing the Java source code
	/// @throws FileNotFoundException the file was not found
	pub fn parse(&mut self, file: &java::io::File) -> crate::com::github::javaparser::parse_result::ParseResult {
		let result: ParseResult<CompilationUnit> = self.parse(COMPILATION_UNIT, &crate::com::github::javaparser::providers::Providers::provider(file, &self.configuration.get_character_encoding()));
		result.get_result().ifPresent(|cu| cu.set_storage(&file.toPath(), &self.configuration.get_character_encoding()));
		return result;
	}

	/// Parses the Java code contained in a file and returns a
	/// {@link CompilationUnit} that represents it.
	/// @param path path to a file containing Java source code
	/// @param encoding encoding of the source code
	/// @return CompilationUnit representing the Java source code
	/// @throws IOException the path could not be accessed
	/// @deprecated set the encoding in the {@link ParserConfiguration}
	pub fn parse(&mut self, path: &java::nio::file::Path, encoding: &java::nio::charset::Charset) -> crate::com::github::javaparser::parse_result::ParseResult {
		let result: ParseResult<CompilationUnit> = self.parse(COMPILATION_UNIT, &crate::com::github::javaparser::providers::Providers::provider(path, encoding))?;
		result.get_result().ifPresent(|cu| cu.set_storage(path, encoding));
		return result;
	}

	/// Parses the Java code contained in a file and returns a
	/// {@link CompilationUnit} that represents it.<br>
	/// @param path path to a file containing Java source code
	/// @return CompilationUnit representing the Java source code
	/// @throws IOException the path could not be accessed
	pub fn parse(&mut self, path: &java::nio::file::Path) -> crate::com::github::javaparser::parse_result::ParseResult {
		let result: ParseResult<CompilationUnit> = self.parse(COMPILATION_UNIT, &crate::com::github::javaparser::providers::Providers::provider(path, &self.configuration.get_character_encoding()))?;
		result.set_source_path(path);
		result.get_result().ifPresent(|cu| cu.set_storage(path, &self.configuration.get_character_encoding()));
		return result;
	}

	/// Parses the Java code contained in a resource and returns a
	/// {@link CompilationUnit} that represents it.<br>
	/// @param path path to a resource containing Java source code. As resource is accessed through a class loader, a
	/// leading "/" is not allowed in pathToResource
	/// @return CompilationUnit representing the Java source code
	/// @throws IOException the path could not be accessed
	pub fn parse_resource(&mut self, path: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(COMPILATION_UNIT, &crate::com::github::javaparser::providers::Providers::resource_provider(path, &self.configuration.get_character_encoding()))?;
	}

	/// Parses the Java code contained in a resource and returns a
	/// {@link CompilationUnit} that represents it.<br>
	/// @param path path to a resource containing Java source code. As resource is accessed through a class loader, a
	/// leading "/" is not allowed in pathToResource
	/// @param encoding encoding of the source code
	/// @return CompilationUnit representing the Java source code
	/// @throws IOException the path could not be accessed
	/// @deprecated set the encoding in the {@link ParserConfiguration}
	pub fn parse_resource(&mut self, path: &java::lang::String, encoding: &java::nio::charset::Charset) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(COMPILATION_UNIT, &crate::com::github::javaparser::providers::Providers::resource_provider(path, encoding))?;
	}

	/// Parses the Java code contained in a resource and returns a
	/// {@link CompilationUnit} that represents it.<br>
	/// @param classLoader the classLoader that is asked to load the resource
	/// @param path path to a resource containing Java source code. As resource is accessed through a class loader, a
	/// leading "/" is not allowed in pathToResource
	/// @return CompilationUnit representing the Java source code
	/// @throws IOException the path could not be accessed
	/// @deprecated set the encoding in the {@link ParserConfiguration}
	pub fn parse_resource(&mut self, class_loader: &java::lang::ClassLoader, path: &java::lang::String, encoding: &java::nio::charset::Charset) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(COMPILATION_UNIT, &crate::com::github::javaparser::providers::Providers::resource_provider(class_loader, path, encoding)?)?;
	}

	/// Parses Java code from a Reader and returns a
	/// {@link CompilationUnit} that represents it.<br>
	/// @param reader the reader containing Java source code. It will be closed after parsing.
	/// @return CompilationUnit representing the Java source code
	pub fn parse(&mut self, reader: &java::io::Reader) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(COMPILATION_UNIT, &crate::com::github::javaparser::providers::Providers::provider(reader))?;
	}

	/// Parses the Java code contained in code and returns a
	/// {@link CompilationUnit} that represents it.
	/// @param code Java source code
	/// @return CompilationUnit representing the Java source code
	pub fn parse(&mut self, code: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(COMPILATION_UNIT, &crate::com::github::javaparser::providers::Providers::provider(code))?;
	}

	/// Parses the Java block contained in a {@link String} and returns a
	/// {@link BlockStmt} that represents it.
	/// @param blockStatement {@link String} containing Java block code
	/// @return BlockStmt representing the Java block
	pub fn parse_block(&mut self, block_statement: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(BLOCK, &crate::com::github::javaparser::providers::Providers::provider(block_statement))?;
	}

	/// Parses the Java statement contained in a {@link String} and returns a
	/// {@link Statement} that represents it.
	/// @param statement {@link String} containing Java statement code
	/// @return Statement representing the Java statement
	pub fn parse_statement(&mut self, statement: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(STATEMENT, &crate::com::github::javaparser::providers::Providers::provider(statement))?;
	}

	/// Parses the Java import contained in a {@link String} and returns a
	/// {@link ImportDeclaration} that represents it.
	/// @param importDeclaration {@link String} containing Java import code
	/// @return ImportDeclaration representing the Java import declaration
	pub fn parse_import(&mut self, import_declaration: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(IMPORT_DECLARATION, &crate::com::github::javaparser::providers::Providers::provider(import_declaration))?;
	}

	/// Parses the Java expression contained in a {@link String} and returns a
	/// {@link Expression} that represents it.
	/// @param expression {@link String} containing Java expression
	/// @return Expression representing the Java expression
	pub fn parse_expression<T>(&mut self, expression: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(EXPRESSION, &crate::com::github::javaparser::providers::Providers::provider(expression))? as ParseResult<T>;
	}

	/// Parses the Java annotation contained in a {@link String} and returns a
	/// {@link AnnotationExpr} that represents it.
	/// @param annotation {@link String} containing Java annotation
	/// @return AnnotationExpr representing the Java annotation
	pub fn parse_annotation(&mut self, annotation: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(ANNOTATION, &crate::com::github::javaparser::providers::Providers::provider(annotation))?;
	}

	/// Parses the Java annotation body declaration(e.g fields or methods) contained in a
	/// {@link String} and returns a {@link BodyDeclaration} that represents it.
	/// @param body {@link String} containing Java body declaration
	/// @return BodyDeclaration representing the Java annotation
	pub fn parse_annotation_body_declaration(&mut self, body: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(ANNOTATION_BODY, &crate::com::github::javaparser::providers::Providers::provider(body))?;
	}

	/// Parses a Java class or interface body declaration(e.g fields or methods) and returns a
	/// {@link BodyDeclaration} that represents it.
	/// @param body the body of a class or interface
	/// @return BodyDeclaration representing the Java interface body
	pub fn parse_body_declaration<T>(&mut self, body: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(CLASS_BODY, &crate::com::github::javaparser::providers::Providers::provider(body))? as ParseResult<T>;
	}

	/// Parses a Java class or interface type name and returns a {@link ClassOrInterfaceType} that represents it.
	/// @param type the type name like a.b.c.X or Y
	/// @return ClassOrInterfaceType representing the type
	pub fn parse_class_or_interface_type(&mut self, r#type: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(CLASS_OR_INTERFACE_TYPE, &crate::com::github::javaparser::providers::Providers::provider(r#type))?;
	}

	/// Parses a Java type name and returns a {@link Type} that represents it.
	/// @param type the type name like a.b.c.X, Y, or int
	/// @return ClassOrInterfaceType representing the type
	pub fn parse_type(&mut self, r#type: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(TYPE, &crate::com::github::javaparser::providers::Providers::provider(r#type))?;
	}

	/// Parses a variable declaration expression and returns a {@link com.github.javaparser.ast.expr.VariableDeclarationExpr}
	/// that represents it.
	/// @param declaration a variable declaration like {@code int x=2;}
	/// @return VariableDeclarationExpr representing the type
	pub fn parse_variable_declaration_expr(&mut self, declaration: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(VARIABLE_DECLARATION_EXPR, &crate::com::github::javaparser::providers::Providers::provider(declaration))?;
	}

	/// Parses the this(...) and super(...) statements that may occur at the start of a constructor.
	/// @param statement a statement like super("hello");
	/// @return the AST for the statement.
	pub fn parse_explicit_constructor_invocation_stmt(&mut self, statement: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(EXPLICIT_CONSTRUCTOR_INVOCATION_STMT, &crate::com::github::javaparser::providers::Providers::provider(statement))?;
	}

	/// Parses a qualified name (one that can have "."s in it) and returns it as a Name.
	/// @param qualifiedName a name like "com.laamella.parameter_source"
	/// @return the AST for the name
	pub fn parse_name(&mut self, qualified_name: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(NAME, &crate::com::github::javaparser::providers::Providers::provider(qualified_name))?;
	}

	/// Parses a simple name (one that can NOT have "."s in it) and returns it as a SimpleName.
	/// @param name a name like "parameter_source"
	/// @return the AST for the name
	pub fn parse_simple_name(&mut self, name: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(SIMPLE_NAME, &crate::com::github::javaparser::providers::Providers::provider(name))?;
	}

	/// Parses a single parameter (a type and a name) and returns it as a Parameter.
	/// @param parameter a parameter like "int[] x"
	/// @return the AST for the parameter
	pub fn parse_parameter(&mut self, parameter: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(PARAMETER, &crate::com::github::javaparser::providers::Providers::provider(parameter))?;
	}

	/// Parses a package declaration and returns it as a PackageDeclaration.
	/// @param packageDeclaration a declaration like "package com.microsoft.java;"
	/// @return the AST for the parameter
	pub fn parse_package_declaration(&mut self, package_declaration: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(PACKAGE_DECLARATION, &crate::com::github::javaparser::providers::Providers::provider(package_declaration))?;
	}

	/// Parses a type declaration and returns it as a TypeDeclaration.
	/// @param typeDeclaration a declaration like "class X {}"
	/// @return the AST for the type declaration
	pub fn parse_type_declaration(&mut self, type_declaration: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(TYPE_DECLARATION, &crate::com::github::javaparser::providers::Providers::provider(type_declaration))?;
	}

	/// Parses a module declaration and returns it as a ModuleDeclaration.
	/// @param moduleDeclaration a declaration like "module X {}"
	/// @return the AST for the module declaration
	/// @see ModuleDeclaration
	pub fn parse_module_declaration(&mut self, module_declaration: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(MODULE_DECLARATION, &crate::com::github::javaparser::providers::Providers::provider(module_declaration))?;
	}

	/// Parses a module directive and returns it as a ModuleDirective.
	/// @param moduleDirective a directive like "opens C;"
	/// @return the AST for the module directive
	/// @see ModuleDirective
	pub fn parse_module_directive(&mut self, module_directive: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(MODULE_DIRECTIVE, &crate::com::github::javaparser::providers::Providers::provider(module_directive))?;
	}

	/// Parses a type parameter and returns it as a TypeParameter
	/// @param typeParameter a parameter like "T extends Serializable"
	/// @return the AST for the type parameter
	pub fn parse_type_parameter(&mut self, type_parameter: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(TYPE_PARAMETER, &crate::com::github::javaparser::providers::Providers::provider(type_parameter))?;
	}

	/// Parses a method declaration and returns it as a MethodDeclaration.
	/// @param methodDeclaration a method declaration like "void foo() {}"
	/// @return the AST for the method declaration
	/// @see MethodDeclaration
	pub fn parse_method_declaration(&mut self, method_declaration: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(METHOD_DECLARATION, &crate::com::github::javaparser::providers::Providers::provider(method_declaration))?;
	}

	/// Parses an array initializer expression and returns it as ArrayInitializerExpr.
	/// @param arrayInitializerExpr an array initializer like "{1,2,3}"
	/// @return the AST for the array initializer expression
	/// @see ArrayInitializerExpr
	pub fn parse_array_initializer_expr(&mut self, array_initializer_expr: &java::lang::String) -> crate::com::github::javaparser::parse_result::ParseResult {
		return self.parse(ARRAY_INITIALIZER_EXPR, &crate::com::github::javaparser::providers::Providers::provider(array_initializer_expr))?;
	}
}