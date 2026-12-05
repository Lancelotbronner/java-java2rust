package java2rust;

import com.github.javaparser.resolution.declarations.ResolvedReferenceTypeDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedTypeParameterDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedTypeParametrizable;
import com.github.javaparser.resolution.types.ResolvedReferenceType;
import com.github.javaparser.resolution.types.ResolvedType;
import com.github.javaparser.utils.Pair;

import java.util.ArrayList;
import java.util.List;
import java.util.StringJoiner;

public class RustTyParams {
	private final ArrayList<Pair<String, String>> params = new ArrayList<>();
	private String implCache;
	private String boundsCache;

	public RustTyParams() {}

	public void analyze(ResolvedTypeParametrizable decl, JavaTranspiler transpiler) {
		analyze(decl, transpiler, null);
	}

	public void analyze(
		ResolvedTypeParametrizable decl,
		JavaTranspiler transpiler,
		RustPackage module
	) {
		analyze(decl.getTypeParameters(), transpiler, module);
	}

	private void analyze(
		List<ResolvedTypeParameterDeclaration> typarams,
		JavaTranspiler transpiler,
		RustPackage module
	) {
		for (ResolvedTypeParameterDeclaration param : typarams) {
			try {
				StringJoiner bounds = new StringJoiner("+");
				for (var bound : param.getBounds()) {
					// T3 (WS5, D13): class bounds (`C extends D` where `D` is a
					// Rust struct/enum) are dropped; interface (trait) bounds and
					// unresolvable bounds are kept (an unresolvable one prints the
					// `/* Java */ <name>` marker, D-MSG).
					ResolvedType bt = bound.getType();
					if (bt.isReferenceType()) {
						ResolvedReferenceType ref = bt.asReferenceType();
						boolean isTrait = ref.getTypeDeclaration()
							.map(ResolvedReferenceTypeDeclaration::isInterface)
							.orElse(false);
						if (!isTrait && transpiler.registry.nameOf(ref.getId()) != null)
							continue;
					}
					bounds.add(transpiler.typeMapper.describe(bt, module));
				}
				params.add(new Pair<>(param.getName(), bounds.toString()));
			} catch (RuntimeException | StackOverflowError e) {
				transpiler.diagnostics.error("Cannot resolve the bounds of type parameter '%s': %s".formatted(
					param.getName(),
					Diagnostics.reason(e)));
				// A bound has nowhere to put a comment, so the parameter prints unbounded
				// and the report above is where the failed bound goes.
				params.add(new Pair<>(param.getName(), ""));
			}
		}
		implCache = toRustImpl();
		boundsCache = toRustBounds();
	}

	private String render(boolean includeBounds) {
		StringJoiner params = new StringJoiner(", ", "<", ">");
		params.setEmptyValue("");
		for (Pair<String, String> param : this.params) {
			params.add(includeBounds && !param.b.isEmpty() ? param.a + ": " + param.b : param.a);
		}
		return params.toString();
	}

	/// `struct A<B: C, D>` becomes `<B, D>`
	private String toRustImpl() {
		return render(false);
	}

	/// `struct A<B: C, D>` becomes `<B: C, D>`
	private String toRustBounds() {
		return render(true);
	}

	public String toImpl() {
		if (implCache == null)
			implCache = toRustImpl();
		return implCache;
	}

	@Override
	public String toString() {
		return toBounds();
	}

	public String toBounds() {
		if (boundsCache == null)
			boundsCache = toRustBounds();
		return boundsCache;
	}
}
