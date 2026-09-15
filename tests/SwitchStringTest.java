import org.junit.jupiter.api.Test;

public class SwitchStringTest {

	@Test
	public void canConvertSwitchOnStringToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					int switchString(String s) {
						switch (s) {
							case "a": return 1;
							default: return 0;
						}
					}
				}
				""", """
				pub struct A;
				
				impl A {
					fn switch_string(&self, s: String) -> i32 {
						match s {
							"a" => 1,
							_ => 0,
						}
					}
				}""");
	}

}
