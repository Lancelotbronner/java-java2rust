use crate::com::github::javaparser::metamodel::*;
use java::lang::annotation::ElementType::METHOD;
use java::lang::annotation::RetentionPolicy::RUNTIME;
use java::lang::annotation::Retention;
use java::lang::annotation::Target;

/// Indicate a derived property of a Node,
/// meaning it does supply useful information,
/// but it does so by taking information from other properties.
/// (Used during generation of the meta model.)
pub trait DerivedProperty {}