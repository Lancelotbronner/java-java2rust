use crate::com::github::javaparser::ast::*;
use java::lang::annotation::ElementType;
use java::lang::annotation::Retention;
use java::lang::annotation::RetentionPolicy;
use java::lang::annotation::Target;

/// Tells tools that this is the constructor which directly initializes all fields (except "range" and "comment")
pub trait AllFieldsConstructor {}