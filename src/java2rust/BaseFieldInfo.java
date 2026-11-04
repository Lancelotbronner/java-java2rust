package java2rust;

import com.github.javaparser.ast.body.VariableDeclarator;
import com.github.javaparser.ast.type.ClassOrInterfaceType;

/// The composed superclass field of a subclass struct (`base: <superclass>`).
/// Rust has no class inheritance, so a Java `extends` becomes an inline field
/// holding the superclass struct — the rollback of D7, which copied the
/// inherited fields into the subclass instead.
public class BaseFieldInfo extends FieldInfo {
	/// The superclass whose struct this field holds.
	public final RustItem superclass;

	BaseFieldInfo(RustItem superclass) {
		// No Java declarator backs this field: the node is a stand-in that only
		// supplies the `base` name.
		super(new VariableDeclarator(new ClassOrInterfaceType(superclass.name), "base"));
		this.superclass = superclass;
	}

	@Override
	public void analyze(JavaTranspiler transpiler) {
		// The same path a supertrait or `impl … for …` position would print: crate
		// path for a `pub` superclass, bare name for a package-private one.
		rustType = superclass.implPath();
	}
}
