package java2rust;

import com.github.javaparser.ast.body.Parameter;
import com.github.javaparser.ast.body.VariableDeclarator;

/// A record's header component, printed as a struct field: `record P(int a)` has no
/// `FieldDeclaration` for `a`, javaparser keeps the components in
/// {@link RecordDeclaration.getParameters} (its own docs: "to access these non-static
/// field declarations, use getParameters()") while {@link RustItem.fields} is filled from
/// the body's declarations. The stand-in declarator supplies the field name the way
/// {@link BaseFieldInfo}'s does; {@link analyze} reads the type from the component node
/// itself, which is inside the parsed unit and therefore still resolves.
public class ComponentFieldInfo extends FieldInfo {
	public final Parameter component;

	ComponentFieldInfo(Parameter component) {
		super(new VariableDeclarator(component.getType().clone(), component.getNameAsString()));
		this.component = component;
	}

	@Override
	public void analyze(JavaTranspiler transpiler) {
		// The component's own type node: the declarator above is detached from the parsed
		// unit, so describing its type could not resolve (D-JDK paths need the solver).
		rustType = transpiler.typeMapper.describe(component.getType());
	}

	@Override
	String defaultValue(JavaTranspiler transpiler) {
		// A component has no initializer, so the struct literal a record constructor builds
		// takes Java's zero value for the component's own type — described from the component
		// node for the same reason as {@link analyze}.
		return javaDefault(transpiler.typeMapper.describe(component.getType()));
	}

}
