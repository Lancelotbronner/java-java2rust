use crate::org::apache::commons::lang3::builder::*;
use java::lang::annotation::ElementType;
use java::lang::annotation::Retention;
use java::lang::annotation::RetentionPolicy;
use java::lang::annotation::Target;

/// Excludes a field from being used by the various {@code reflectionEquals} methods defined on {@link EqualsBuilder}.
/// @since 3.5
pub trait EqualsExclude {}