use crate::com::github::javaparser::ast::CompilationUnit;
use crate::com::github::javaparser::ast::ImportDeclaration;
use crate::com::github::javaparser::ast::PackageDeclaration;
use crate::com::github::javaparser::ast::body::BodyDeclaration;
use crate::com::github::javaparser::ast::body::MethodDeclaration;
use crate::com::github::javaparser::ast::body::Parameter;
use crate::com::github::javaparser::ast::body::TypeDeclaration;
use crate::com::github::javaparser::ast::expr;
use crate::com::github::javaparser::ast::modules::ModuleDeclaration;
use crate::com::github::javaparser::ast::modules::ModuleDirective;
use crate::com::github::javaparser::ast::stmt::BlockStmt;
use crate::com::github::javaparser::ast::stmt::ExplicitConstructorInvocationStmt;
use crate::com::github::javaparser::ast::stmt::Statement;
use crate::com::github::javaparser::ast::r#type::ClassOrInterfaceType;
use crate::com::github::javaparser::ast::r#type::Type;
use crate::com::github::javaparser::ast::r#type::TypeParameter;

/// The start production for JavaParser.
/// Tells JavaParser what piece of Java code it can expect.
/// For example,
/// COMPILATION_UNIT indicates a complete Java file,
/// and CLASS_BODY would indicate the part of a class that is within { and }.
/// @see JavaParser#parse(ParseStart, Provider)
pub trait ParseStart<R> {
	fn parse(&self, parser: &crate::com::github::javaparser::generated_java_parser::GeneratedJavaParser) -> R;
}