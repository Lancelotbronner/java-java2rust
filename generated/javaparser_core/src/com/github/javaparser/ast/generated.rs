use crate::com::github::javaparser::ast::*;
use java::lang::*;
use java::lang::annotation::ElementType::*;
use java::lang::annotation::RetentionPolicy::SOURCE;
use java::lang::annotation::Retention;
use java::lang::annotation::Target;

/// Copied from javax.annotation.Generated and reduced a bit.
/// <p>
/// Indicates a part of the code that was generated,
/// and will be overwritten the next time the generators are run.
pub trait Generated {
	fn value(&self) -> &[String];
}