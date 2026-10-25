package java2rust;

import com.github.javaparser.quality.NotNull;
import com.github.javaparser.resolution.declarations.ResolvedClassDeclaration;
import com.github.javaparser.resolution.declarations.ResolvedRecordDeclaration;
import com.github.javaparser.resolution.types.ResolvedReferenceType;

import java.util.ArrayList;
import java.util.List;
import java.util.Objects;
import java.util.StringJoiner;

public class RustImpls {
	private final RustItem item;
	private final RustTyParams params;
	private final List<String> traits = new ArrayList<>();
	private final List<String> problems = new ArrayList<>();

	public RustImpls(RustItem item, RustTyParams params) {
		this.item = item;
		this.params = params;
	}

	public boolean isEmpty() {
		return traits.isEmpty() && problems.isEmpty();
	}

	public void analyze(ResolvedClassDeclaration decl, JavaTranspiler transpiler) {
		try {
			analyze(decl.getAllInterfaces(), transpiler);
		} catch (Throwable e) {
			System.err.printf("In RustImpl analysis: %s\n", e.getLocalizedMessage());
		}
	}

	private void analyze(
		@NotNull List<ResolvedReferenceType> implemented,
		JavaTranspiler transpiler
	) {
		Objects.requireNonNull(implemented);
		for (ResolvedReferenceType i : implemented) {
			try {
				// Registered traits print their implPath (`pub` → crate path,
				// otherwise bare); unregistered ones fall back to describe.
				RustItem item = transpiler.item(i.getId());
				traits.add(item != null ? item.implPath() : transpiler.describe(i));
			} catch (Throwable e) {
				System.err.printf("In RustImpl analysis: %s\n", e.getLocalizedMessage());
				problems.add("%s".formatted(e.getMessage()));
			}
		}
	}

	public void analyze(ResolvedRecordDeclaration decl, JavaTranspiler transpiler) {
		// Note: As records cannot implement interfaces this is expected to always be null
		if (decl.getAllInterfaces() != null)
			analyze(decl.getAllInterfaces(), transpiler);
	}

	@Override
	public String toString() {
		StringBuilder sb = new StringBuilder();

		StringJoiner traits = new StringJoiner("\n\n");
		for (String trait : this.traits)
			traits.add("impl%s %s for %s%s {}".formatted(
				params.toBounds(),
				trait,
				item.name,
				params.toImpl()));
		sb.append(traits);

		StringJoiner problems = new StringJoiner("\n", "/* ", " */");
		problems.setEmptyValue("");
		for (String problem : this.problems)
			problems.add(problem);
		sb.append(problems);

		return sb.toString();
	}
}
