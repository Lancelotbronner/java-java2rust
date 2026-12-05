use crate::org::apache::commons::lang3::builder::*;
use java::lang::annotation::ElementType;
use java::lang::annotation::Retention;
use java::lang::annotation::RetentionPolicy;
use java::lang::annotation::Target;

/// Excludes a field from being used by the {@link ReflectionDiffBuilder}.
/// @since 3.13.0
pub trait DiffExclude {}