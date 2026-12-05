use crate::com::github::javaparser::printer::configuration::*;
use crate::com::github::javaparser::ast::import_declaration::ImportDeclaration;
use crate::com::github::javaparser::ast::node_list::NodeList;
use java::util::List;

pub trait ImportOrderingStrategy {
	/// Sort the list of imports into groups.
	/// <p>
	/// Consider that we have the following list of imports as argument:
	/// <br>
	/// <pre>
	/// import java.util.List;
	/// import com.github.javaparser.ast.NodeList;
	/// import com.github.javaparser.ast.ImportDeclaration;
	/// </pre>
	/// <p>
	/// And we want the imports to look like this: (Note the spacing between imports)
	/// <pre>
	/// import java.util.List;
	/// import com.github.javaparser.ast.NodeList;
	/// import com.github.javaparser.ast.ImportDeclaration;
	/// </pre>
	/// <p>
	/// In this case, we have two groups of imports. The first group contains only import for java.util.List,
	/// while the second group contains NodeList and ImportDeclaration.
	/// <p>
	/// For this example this method should return 2 groups in the list, and the first group should have
	/// exactly 1 import, while the second group should have 2 imports.
	/// @param imports The imports to be ordered.
	/// @return The group of sorted imports.
	fn sort_imports(&self, imports: &NodeList) -> List;

	fn set_sort_imports_alphabetically(&self, sort_alphabetically: bool);

	fn is_sort_imports_alphabetically(&self) -> bool;
}