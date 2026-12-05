package java2rust;

import com.github.javaparser.ast.body.VariableDeclarator;
import com.github.javaparser.ast.type.ClassOrInterfaceType;
import org.jspecify.annotations.Nullable;

/// The composed superclass field of a subclass struct (`base: <superclass>`).
/// Rust has no class inheritance, so a Java `extends` becomes an inline field
/// holding the superclass struct.
public class BaseFieldInfo extends FieldInfo {
	/// The superclass whose struct this field holds; null when this run prints no item
	/// for it and an assumed crate owns that type (D-JDK).
	public final @Nullable RustItem superclass;
	private final RustPackage module;
	private final String assumed;

	BaseFieldInfo(RustItem superclass, RustPackage module) {
		// No Java declarator backs this field: the node is a stand-in that only
		// supplies the `base` name.
		super(new VariableDeclarator(new ClassOrInterfaceType(superclass.name), "base"));
		this.superclass = superclass;
		this.module = module;
		this.assumed = null;
	}

	/// D-JDK: the JDK is not transpiled, a `java` crate mirroring it is assumed, so
	/// `extends RuntimeException` composes that crate’s own type. The implicit `java.lang`
	/// import can shorten its printed name; an inherited member reached through `self.base`
	/// still lives on that JDK type (cf. {@link TypeMapper}).
	BaseFieldInfo(String qualifiedName, RustPackage module) {
		super(new VariableDeclarator(
			new ClassOrInterfaceType(qualifiedName.substring(qualifiedName.lastIndexOf('.') + 1)),
			"base"));
		this.superclass = null;
		this.module = module;
		int lastDot = qualifiedName.lastIndexOf('.');
		String packageName = lastDot < 0 ? "" : qualifiedName.substring(0, lastDot);
		String simpleName = qualifiedName.substring(lastDot + 1);
		this.assumed = module.importsType(qualifiedName, qualifiedName, packageName) ? Java2Rust.escapeKeyword(
			simpleName) : qualifiedName.replace(".", "::");
	}

	@Override
	public void analyze(JavaTranspiler transpiler) {
		// Resolve the superclass through the same unit visibility rules as a supertrait;
		// when no import applies, TypeMapper keeps its registered D-PATH.
		rustType = superclass != null && superclass.resolved != null ? transpiler.typeMapper.describe(
			superclass.resolved,
			module) : superclass != null ? superclass.implPath() : assumed;
	}

	@Override
	String defaultValue(JavaTranspiler transpiler) {
		// The half Java builds with the implicit no-argument `super()` - the superclass
		// constructor this transpiler prints for it. Recomputed rather than read from
		// rustType: {@link RustItem.analyzeMembers} renders a constructor before it
		// analyzes the fields. A real `super(<args>)` replaces this entry instead, see
		// {@link ConstructorInfo}.
		final String type = superclass != null && superclass.resolved != null ? transpiler.typeMapper.describe(
			superclass.resolved,
			module) : superclass != null ? superclass.implPath() : assumed;
		return type + "::new()";
	}
}
