use crate::com::github::javaparser::metamodel::*;
use java::lang::annotation::ElementType::FIELD;
use java::lang::annotation::RetentionPolicy::RUNTIME;
use java::lang::annotation::Retention;
use java::lang::annotation::Target;

/// Indicate an internal property of a Node,
/// meaning it is not part of the meta model.
/// (Used during generation of the meta model.)
pub trait InternalProperty {}