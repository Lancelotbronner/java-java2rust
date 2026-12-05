use crate::org::apache::commons::lang3::builder::*;
use java::lang::annotation::ElementType;
use java::lang::annotation::Retention;
use java::lang::annotation::RetentionPolicy;
use java::lang::annotation::Target;

/// Use this annotation on the fields to get the summary instead of the detailed
/// information when using {@link ReflectionToStringBuilder}.
/// <p>
/// Notice that not all {@link ToStringStyle} implementations support the
/// appendSummary method.
/// </p>
/// @since 3.8
pub trait ToStringSummary {}