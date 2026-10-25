package java2rust;

import com.github.javaparser.ast.body.MethodDeclaration;
import com.github.javaparser.ast.comments.Comment;
import com.github.javaparser.ast.expr.AnnotationExpr;
import com.github.javaparser.ast.expr.Expression;
import com.github.javaparser.ast.stmt.BlockStmt;
import com.github.javaparser.ast.stmt.ExpressionStmt;
import com.github.javaparser.ast.stmt.ReturnStmt;
import com.github.javaparser.ast.stmt.Statement;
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
	/// The one-statement body rendered as a bare expression, if applicable.
	private String inline;

	public RustMethod(RustItem item, MethodDeclaration java, ResolvedMethodDeclaration resolved) {
		this.item = item;
		this.java = java;
		this.resolved = resolved == null ? java.resolve() : resolved;
		id = this.resolved.getQualifiedSignature();
		this.visibility = RustVisibility.pub(java.isPublic());
		this.name = Java2Rust.escapeKeyword(Java2Rust.camelCaseToSnakeCase(java.getNameAsString()));
		// D9: static methods are associated functions — no `&self`.
		params = new RustParams(java.isStatic() ? null : RustSelf.REF, java.getParameters());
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
		if (java.getBody().isPresent()) {
			body = " " + transpiler.describe(java.getBody().orElse(null), this);
			inline = inlineBody(transpiler);
		}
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

	/// For one-statement bodies, the statement's expression rendered bare
	/// (no `return` keyword, no `;`) — used by impl-for entries.
	private String inlineBody(JavaTranspiler transpiler) {
		BlockStmt b = java.getBody().get();
		if (b.getStatements().size() != 1)
			return null;
		Statement s = b.getStatements().get(0);
		Expression expr = s instanceof ReturnStmt r
			? r.getExpression().orElse(null)
			: s instanceof ExpressionStmt e ? e.getExpression() : null;
		if (expr == null)
			return null;
		try {
			RustVisitor v = new RustVisitor(transpiler);
			v.method = this;
			v.item = item;
			expr.accept(v, null);
			return v.toString();
		} catch (Throwable t) {
			System.err.printf("In inlineBody: %s\n", t.getLocalizedMessage());
			return null;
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

	/// Renders this method as a class-trait entry: the body is dropped even
	/// when present (implementations live in the impl-for blocks).
	public String toClassTraitMethod() {
		return commentPrefix() + "fn " + name + typarams + params + returnType + ";";
	}

	/// Renders this method as an impl-block entry: no `pub` visibility,
	/// one-statement bodies inline, abstract methods get an empty body.
	public String toImplMethod() {
		String b = inline != null ? " { " + inline + " }" : (hasBody() ? body : " {}");
		return commentPrefix() + "fn " + name + typarams + params + returnType + b;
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
