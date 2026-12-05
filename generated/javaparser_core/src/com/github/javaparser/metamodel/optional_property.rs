use crate::com::github::javaparser::metamodel::*;
use java::lang::annotation::ElementType::FIELD;
use java::lang::annotation::RetentionPolicy::RUNTIME;
use java::lang::annotation::Retention;
use java::lang::annotation::Target;

/// Indicate an optional property of a Node.
/// (Used during generation of the meta model.)
pub trait OptionalProperty {}