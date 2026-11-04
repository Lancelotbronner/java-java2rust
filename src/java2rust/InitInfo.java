package java2rust;

import com.github.javaparser.ast.body.BodyDeclaration;
import com.github.javaparser.ast.body.InitializerDeclaration;
import com.github.javaparser.ast.body.TypeDeclaration;

/// Info for an `InitializerDeclaration` (static block), stored on the node
/// (see {@link RustData}).
public class InitInfo extends FunctionInfo {
	public final InitializerDeclaration java;

	public InitInfo(RustItem item, InitializerDeclaration java) {
		super(item, id(java), "init", RustVisibility.INFERRED, RustParams.EMPTY);
		this.java = java;
	}

	private static String id(InitializerDeclaration java) {
		TypeDeclaration<?> ty = ((BodyDeclaration<?>)(java.getParentNode().get())).asTypeDeclaration();
		return ty.getFullyQualifiedName().orElse(ty.getNameAsString());
	}

	@Override
	boolean isStatic() {
		return java.isStatic();
	}

	@Override
	public String toString() {
		return "init %s".formatted(java.getBody());
	}
}
