import org.junit.jupiter.api.Test;

public class VarTest {

	@Test
	public void canConvertVarInferenceToRust() {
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
						let x: /* VarTypevar
						*/  = 1;
						let s: /* VarTypevar
						*/  = "str";
						let l: /* VarTypevar
						*/  = java.util.List::of(1, 2);
					}
				}""");
	}

}
