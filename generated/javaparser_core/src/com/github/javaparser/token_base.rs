use crate::com::github::javaparser::generated_java_parser_constants::GeneratedJavaParserConstants::GT;

/// Base class for the generated {@link Token}
struct TokenBase {
	real_kind: i32 = GT,
	java_token: crate::com::github::javaparser::java_token::JavaToken = null,
}