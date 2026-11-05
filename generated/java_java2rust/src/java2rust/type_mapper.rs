use javaparser_core::com::github::javaparser::ast::r#type::Type;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedInterfaceDeclaration;
use javaparser_core::com::github::javaparser::resolution::declarations::ResolvedReferenceTypeDeclaration;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedReferenceType;
use javaparser_core::com::github::javaparser::resolution::types::ResolvedType;
// use org::jspecify::annotations::NonNull;  // no such package in this run
// use org::jspecify::annotations::Nullable;  // no such package in this run
use java::util::function::Supplier;

#[derive(Debug, Hash, Eq, PartialEq)]
pub struct TypeMapper;