package java2rust;

import com.github.javaparser.ast.body.Parameter;
import org.jspecify.annotations.Nullable;

import java.util.Collections;
import java.util.List;
import java.util.Objects;
import java.util.StringJoiner;

public class RustParams {
	public static final RustParams EMPTY = new RustParams(null, Collections.emptyList());

	private final List<RustParam> params;
	public @Nullable RustSelf self;
	private String cache;

	public RustParams(@Nullable RustSelf self, List<Parameter> java) {
		this.self = self;
		params = java.stream().map(RustParam::new).toList();
	}

	public void analyze(JavaTranspiler transpiler) {
		for (RustParam param : params)
			param.analyze(transpiler);
		cache = toRust();
	}

	private String toRust() {
		StringJoiner params = new StringJoiner(", ", "(", ")");
		if (self != null)
			params.add(self.template());
		for (RustParam param : this.params)
			params.add(param.toString());
		return params.toString();
	}

	public boolean isMutSelf() {
		if (self == null) return false;
		return self.isMut();
	}

	public void mutateSelf() {
		if (self == null) return;
		self = self.mut().get();
		// The rendered parameter list has to pick the new `self` up.
		cache = null;
	}

	/// The declared parameter count — a call's arity, for matching it against a
	/// candidate member (see {@link RustVisitor.propagates}).
	public int size() {
		return params.size();
	}

	public RustParam java(String name) {
		return params
			.stream()
			.filter(p -> Objects.equals(p.java.getNameAsString(), name))
			.findFirst()
			.orElse(null);
	}

	public RustParam java(Parameter parameter) {
		return params
			.stream()
			.filter(p -> p.java == parameter)
			.findFirst()
			.orElse(null);
	}

	@Override
	public String toString() {
		if (cache == null)
			cache = toRust();
		return cache;
	}
}
