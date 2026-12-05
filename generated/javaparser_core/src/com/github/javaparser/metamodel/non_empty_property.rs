use crate::com::github::javaparser::metamodel::*;
use java::lang::annotation::ElementType::FIELD;
use java::lang::annotation::ElementType::METHOD;
use java::lang::annotation::RetentionPolicy::RUNTIME;
use java::lang::annotation::Retention;
use java::lang::annotation::Target;

/// Indicate that leaving this property empty does not lead to a correct AST.
/// Empty means either empty string or empty collection.
/// (Used during generation of the meta model.)
pub trait NonEmptyProperty {}