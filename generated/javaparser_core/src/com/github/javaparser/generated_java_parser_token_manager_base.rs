use crate::com::github::javaparser::ast::comments;
use java::util::ArrayDeque;
use crate::com::github::javaparser::generated_java_parser_constants::GeneratedJavaParserConstants::*;

/// Base class for {@link com.github.javaparser.GeneratedJavaParserTokenManager}
struct GeneratedJavaParserTokenManagerBase;

impl GeneratedJavaParserTokenManagerBase {
	/// Create a TokenRange that spans exactly one token
	fn token_range(token: &crate::com::github::javaparser::token::Token) -> crate::com::github::javaparser::token_range::TokenRange {
		let java_token: JavaToken = token.javaToken;
		return TokenRange::new(java_token, java_token);
	}

	fn is_markdown_comment_line_candidate(token: &crate::com::github::javaparser::token::Token) -> bool {
		return token.kind == SINGLE_LINE_COMMENT && token.image.startsWith("///");
	}

	fn create_markdown_comment_from_token_list(tokens: &java::util::ArrayDeque) -> crate::com::github::javaparser::ast::comments::markdown_comment::MarkdownComment {
		if tokens.isEmpty() {
			return Err(IllegalArgumentException::new("Cannot create markdown comment from empty token list"));
		}
		// should be filtered out.
		while !tokens.isEmpty() && TokenTypes::is_whitespace(tokens.peekLast().kind)? {
			let last_token: Token = tokens.removeLast();
			if TokenTypes::is_comment(last_token.kind)? {
				tokens.addLast(last_token);
				break;
			} else {
				if tokens.isEmpty() {
					return Err(IllegalArgumentException::new("createMarkdownCommentFromTokenList may not be called with a token list consisting only of whitespace tokens"));
				}
				if TokenTypes::is_end_of_line_token(last_token.kind)? {
					if TokenTypes::is_comment(tokens.peekLast().kind)? {
						break;
					}
				}
			}
		}
		let range: TokenRange = TokenRange::new(tokens.peekFirst().javaToken, tokens.peekLast().javaToken);
		let content_builder: StringBuilder = StringBuilder::new();
		for token in tokens {
			content_builder.append(token.image);
		}
		return MarkdownComment::new(range, &content_builder.toString());
	}

	/// Since comments are completely captured in a single token, including their delimiters, deconstruct them here so we
	/// can turn them into nodes later on.
	fn create_comment_from_token(token: &crate::com::github::javaparser::token::Token) -> crate::com::github::javaparser::ast::comments::comment::Comment {
		let comment_text: String = token.image;
		if token.kind == JAVADOC_COMMENT {
			return TraditionalJavadocComment::new(&crate::com::github::javaparser::generated_java_parser_token_manager_base::GeneratedJavaParserTokenManagerBase::token_range(token), &comment_text.substring(3, comment_text.length() - 2));
		} else if token.kind == MULTI_LINE_COMMENT {
			return BlockComment::new(&crate::com::github::javaparser::generated_java_parser_token_manager_base::GeneratedJavaParserTokenManagerBase::token_range(token), &comment_text.substring(2, comment_text.length() - 2));
		} else if token.kind == SINGLE_LINE_COMMENT {
			return LineComment::new(&crate::com::github::javaparser::generated_java_parser_token_manager_base::GeneratedJavaParserTokenManagerBase::token_range(token), &comment_text.substring(2));
		}
		return Err(AssertionError::new("Unexpectedly got passed a non-comment token."));
	}
}