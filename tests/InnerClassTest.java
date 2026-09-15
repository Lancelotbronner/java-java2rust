import org.junit.jupiter.api.Test;

public class InnerClassTest {

	@Test
	public void canConvertInnerClassesToRust() {
		Java2Rust.assertConversion(
			"""
				public class A {
					int x = 1;
					class Inner {
						int m() { return x; }
					}
					static class Nested {
						int m() { return 1; }
					}
					void m() {
						class Local {
							int m() { return 2; }
						}
					}
				}
				""", """
				pub struct A {
					x: i32 = 1,
				}
				
				impl A {
					fn m(&self) {
						/* LocalClassDeclarationStmtclass Local {
					
					    int m() {
					        return 2;
					    }
					}
						*/\s
					}
				}
				
				struct Inner;
				
				impl Inner {
					fn m(&self) -> i32 {
						return ;
					}
				}
				
				struct Nested;
				
				impl Nested {
					fn m(&self) -> i32 {
						return 1;
					}
				}
				
				struct Local;
				
				impl Local {
					fn m(&self) -> i32 {
						return 2;
					}
				}""");
	}

}
