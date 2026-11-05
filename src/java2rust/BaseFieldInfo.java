package java2rust;

import com.github.javaparser.ast.body.VariableDeclarator;
import com.github.javaparser.ast.type.ClassOrInterfaceType;
import org.jspecify.annotations.Nullable;

/// The composed superclass field of a subclass struct (`base: <superclass>`).
/// Rust has no class inheritance, so a Java `extends` becomes an inline field
/// holding the superclass struct — the rollback of D7, which copied the
/// inherited fields into the subclass instead.
public class BaseFieldInfo extends FieldInfo {
	/// The superclass whose struct this field holds; null when this run prints no item
	/// for it and an assumed crate owns that type (D-JDK).
	public final @Nullable RustItem superclass;
	private final String assumed;

	BaseFieldInfo(RustItem superclass) {
		// No Java declarator backs this field: the node is a stand-in that only
		// supplies the `base` name.
		super(new VariableDeclarator(new ClassOrInterfaceType(superclass.name), "base"));
		this.superclass = superclass;
		this.assumed = null;
	}

	/// D-JDK: the JDK is not transpiled, a `java` crate mirroring it is assumed, so
	/// `extends RuntimeException` composes that crate’s own type — `base: java::lang::RuntimeException`
	/// — and an inherited member reached through `self.base` lives on it exactly as a JDK
	/// parameter type does (cf. {@link TypeMapper}).
	BaseFieldInfo(String qualifiedName) {
		super(
			new VariableDeclarator(
				new ClassOrInterfaceType(qualifiedName.substring(qualifiedName.lastIndexOf('.') + 1)),
				"base"));
		this.superclass = null;
		this.assumed = qualifiedName.replace(".", "::");
	}

	@Override
	public void analyze(JavaTranspiler transpiler) {
		// The same path a supertrait or `impl … for …` position would print: crate
		// path for a `pub` superclass, bare name for a package-private one.
		rustType = superclass != null ? superclass.implPath() : assumed;
	}

	@Override
	String defaultValue(JavaTranspiler transpiler) {
		// The half Java builds with the implicit no-argument `super()` - the superclass
		// constructor this transpiler prints for it. Recomputed rather than read from
		// rustType: {@link RustItem.analyzeMembers} renders a constructor before it
		// analyzes the fields. A real `super(<args>)` replaces this entry instead, see
		// {@link ConstructorInfo}.
		final String type = superclass != null ? superclass.implPath() : assumed;
		return type + "::new()";
	}
}
