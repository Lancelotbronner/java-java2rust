use crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
use crate::com::github::javaparser::ast::import_declaration::ImportDeclaration;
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

/// The start production for JavaParser.
/// Tells JavaParser what piece of Java code it can expect.
/// For example,
/// COMPILATION_UNIT indicates a complete Java file,
/// and CLASS_BODY would indicate the part of a class that is within { and }.
/// @see JavaParser#parse(ParseStart, Provider)
pub trait ParseStart<R> {
	fn parse(&self, parser: &crate::com::github::javaparser::generated_java_parser::GeneratedJavaParser) -> R;
}