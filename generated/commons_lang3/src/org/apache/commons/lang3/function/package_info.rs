///! Provides functional interfaces to complement those in {@code java.lang.function} and utilities for working with Java
///! 8 lambdas.
///! <p>
///! Contains failable functional interfaces that address the fact that lambdas are supposed not to throw Exceptions, at
///! least not checked Exceptions, A.K.A. instances of {@link Exception}. A failable functional interface
///! declares a type of Exception that may be raised if the function fails.
///! </p>
///! @since 3.11

use crate::org::apache::commons::lang3::function::*;

