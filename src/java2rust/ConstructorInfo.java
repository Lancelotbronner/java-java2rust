package java2rust;

import com.github.javaparser.ast.body.ConstructorDeclaration;
import com.github.javaparser.ast.type.ReferenceType;
import com.github.javaparser.resolution.declarations.ResolvedConstructorDeclaration;
import com.github.javaparser.resolution.types.ResolvedType;

import java.util.stream.Collectors;

/// Info for a `ConstructorDeclaration`, stored on the node (see {@link RustData}).
public class ConstructorInfo extends FunctionInfo {
	public final ConstructorDeclaration java;
	public final ResolvedConstructorDeclaration resolved;

	public ConstructorInfo(
		RustItem item,
		ConstructorDeclaration java,
		ResolvedConstructorDeclaration resolved
	) {
		super(
			item,
			(resolved == null ? java.resolve() : resolved).getQualifiedSignature(),
			"new",
			RustVisibility.pub(java.isPublic()),
			new RustParams(null, java.getParameters()));
		this.java = java;
		this.resolved = resolved == null ? java.resolve() : resolved;
	}

	@Override
	public String toString() {
		return visibility + "fn " + name + typarams + params + returnType + body;
	}

	@Override
	protected void prepare(JavaTranspiler transpiler) {
		typarams.analyze(resolved, transpiler);
		params.analyze(transpiler);
	}

	@Override
	protected void thrown(JavaTranspiler transpiler) {
		for (ReferenceType ty : java.getThrownExceptions())
			thrown.add(ty.resolve());
	}

	@Override
	protected void render(JavaTranspiler transpiler) {
		String successType = transpiler.typeMapper.describe(resolved.declaringType());
		returnType = " -> %s ".formatted(successType);
		//TODO: body should start with `let mut self = MyType {}` and end with `self`
		body = transpiler.describe(java.getBody(), this);
		if (!thrown.isEmpty()) {
			String errorType = thrown
				.stream()
				.map(ResolvedType::describe)
				.collect(Collectors.joining(" | "));
			returnType = " /* thrown(%s) */%s".formatted(errorType, returnType);
		}
	}
}
