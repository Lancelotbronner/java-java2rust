package java2rust;

import com.github.javaparser.ast.body.MethodDeclaration;
import com.github.javaparser.ast.comments.Comment;
import com.github.javaparser.ast.expr.AnnotationExpr;
import com.github.javaparser.ast.type.ReferenceType;
import com.github.javaparser.resolution.declarations.ResolvedMethodDeclaration;
import com.github.javaparser.resolution.types.ResolvedType;
import org.jspecify.annotations.NonNull;

import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.stream.Collectors;

public class RustMethod implements IRustFunction {
	public final MethodDeclaration java;
	public final ResolvedMethodDeclaration resolved;
	public final String id;
	public final RustVisibility visibility;
	public final String name;
	public final RustTyParams typarams = new RustTyParams();
	private final RustParams params;
	private final Set<ResolvedType> thrown = new HashSet<>();
	private final RustCalls calls = new RustCalls();
	public final List<Comment> orphans = new ArrayList<>();
	public final List<String> attributes = new ArrayList<>();
	/// True when the body contains a `yield` — the method prints as a nightly `gen fn`.
	public final boolean isGen;
	public RustItem item;
	private String returnType;
	private String body;

	public RustMethod(RustItem item, MethodDeclaration java, ResolvedMethodDeclaration resolved) {
		this.item = item;
		this.java = java;
		this.resolved = resolved == null ? java.resolve() : resolved;
		id = this.resolved.getQualifiedSignature();
		this.visibility = RustVisibility.pub(java.isPublic());
		this.name = Java2Rust.escapeKeyword(Java2Rust.camelCaseToSnakeCase(java.getNameAsString()));
		params = new RustParams(RustSelf.REF, java.getParameters());
		for (AnnotationExpr a : java.getAnnotations()) {
			String attr = toRustAttribute(a);
			if (attr != null)
				attributes.add(attr);
		}
		// D12: `#[test]` is only legal on free functions — drop `&self` so
		// `@Test` methods print without a receiver. Shared IR fix: both the
		// `impl` body (toString) and trait methods (toTraitMethod) use `params`,
		// and `mutateSelf()` is a no-op when `self` is null.
		if (attributes.contains("#[test]"))
			params.self = null;
		isGen = java.getBody().isPresent()
			&& !java.getBody().get().findAll(com.github.javaparser.ast.stmt.YieldStmt.class).isEmpty();
	}

	public void analyze(JavaTranspiler transpiler, RustItem item) {
		typarams.analyze(resolved, transpiler);
		params.analyze(transpiler);
		calls.analyze(transpiler);
		// Assign all thrown errors
		for (IRustFunction callee : calls.callees)
			thrown.addAll(callee.thrown());
		for (ReferenceType ty : java.getThrownExceptions())
			thrown.add(ty.resolve());
		// Method analysis
		String successType = transpiler.describe(java.getType());
		returnType = java.getType().isVoidType() ? "" : " -> %s".formatted(successType);
		if (java.getBody().isPresent())
			body = " " + transpiler.describe(java.getBody().orElse(null), this);
		// WS4 pin (canConvertMultipleResourcesToRust): a value-returning fn does
		// not carry the thrown comment (its Err model is open — see the
		// divergent match arms in RustVisitor.visit(TryStmt)); void fns keep it.
		if (!thrown.isEmpty() && java.getType().isVoidType()) {
			String errorType = thrown
				.stream()
				.map(ResolvedType::describe)
				.sorted()
				.collect(Collectors.joining(" | "));
			returnType = " /* thrown(%s) */%s".formatted(errorType, returnType);
		}
	}

	private String commentPrefix() {
		StringBuilder sb = new StringBuilder();
		for (Comment orphan : orphans) {
			String rendered = Java2Rust.renderComment(orphan);
			if (!rendered.isEmpty())
				sb.append(rendered).append('\n');
		}
		String comment = Java2Rust.renderComment(java.getComment().orElse(null));
		if (!comment.isEmpty())
			sb.append(comment).append('\n');
		return sb.toString();
	}

	private String attributesPrefix() {
		StringBuilder sb = new StringBuilder();
		for (String attr : attributes)
			sb.append(attr).append('\n');
		return sb.toString();
	}

	private boolean hasBody() {
		return java.getBody().isPresent();
	}

	/// Maps a Java annotation to its Rust attribute; null if it has no Rust counterpart.
	private static String toRustAttribute(AnnotationExpr a) {
		return switch (a.getName().getIdentifier()) {
			case "Test" -> "#[test]";
			default -> null;
		};
	}

	@Override
	public String toString() {
		return commentPrefix() + attributesPrefix() + visibility + (isGen ? "gen fn " : "fn ") + name + typarams + params + returnType + (hasBody() ? body : " {}");
	}

	/// Renders this method as a trait method declaration (no `pub` visibility).
	public String toTraitMethod() {
		return commentPrefix() + "fn " + name + typarams + params + returnType + (hasBody() ? body : ";");
	}

	@Override
	public RustItem item() { return item; }

	@Override
	public @NonNull RustParams params() {
		return params;
	}

	@Override
	public RustCalls calls() {
		return calls;
	}

	@Override
	public Set<ResolvedType> thrown() {
		return thrown;
	}
}
