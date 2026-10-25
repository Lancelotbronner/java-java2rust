import org.junit.jupiter.api.Test;

public class VarTest {

	@Test
	public void canConvertVarInferenceToRust() {
		// D2: call scopes strip to the simple name (java::util::List::of → List::of)
		Java2Rust.assertConversion(
			"""
				public class A {
					void m() {
						var x = 1;
						var s = "str";
						var l = java.util.List.of(1, 2);
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn m(&self) {
						let x = 1;
						let s = "str";
						let l = List::of(1, 2);
					}
				}""");
	}

}
