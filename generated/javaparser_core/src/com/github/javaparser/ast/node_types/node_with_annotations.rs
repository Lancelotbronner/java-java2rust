use crate::com::github::javaparser::static_java_parser::StaticJavaParser::parseExpression;
use crate::com::github::javaparser::static_java_parser::StaticJavaParser::parseName;
use crate::com::github::javaparser::ast::node::Node;
use crate::com::github::javaparser::ast::node_list::NodeList;
use crate::com::github::javaparser::ast::expr;
use java::lang::annotation::Annotation;
use java::util::Optional;

/// A node that can be annotated.
/// @author Federico Tomassetti
/// @since July 2014
pub trait NodeWithAnnotations<N: crate::com::github::javaparser::ast::node::Node> {
	fn get_annotations(&self) -> crate::com::github::javaparser::ast::node_list::NodeList;

	fn set_annotations(&self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> N;

	fn try_add_import_to_parent_compilation_unit(&self, clazz: &java::lang::Class);

	fn get_annotation(&self, i: i32) -> crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr {
		return self.get_annotations().get(i);
	}

	fn set_annotation(&self, i: i32, element: &crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr) -> N {
		self.get_annotations().set(i, element)?;
		return self as N;
	}

	fn add_annotation(&self, element: &crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr) -> N {
		self.get_annotations().add(element);
		return self as N;
	}

	/// Annotates this
	/// @param name the name of the annotation
	/// @return this
	fn add_annotation(&self, name: &java::lang::String) -> N {
		let annotation: NormalAnnotationExpr = NormalAnnotationExpr::new(&crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_name(name), NodeList::new());
		self.add_annotation(annotation);
		return self as N;
	}

	/// Annotates this
	/// @param name the name of the annotation
	/// @return the {@link NormalAnnotationExpr} added
	fn add_and_get_annotation(&self, name: &java::lang::String) -> crate::com::github::javaparser::ast::expr::normal_annotation_expr::NormalAnnotationExpr {
		let annotation: NormalAnnotationExpr = NormalAnnotationExpr::new(&crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_name(name), NodeList::new());
		self.add_annotation(annotation);
		return annotation;
	}

	/// Annotates this node and automatically add the import
	/// @param clazz the class of the annotation
	/// @return this
	fn add_annotation(&self, clazz: &java::lang::Class) -> N {
		self.try_add_import_to_parent_compilation_unit(clazz);
		return self.add_annotation(&clazz.getSimpleName());
	}

	/// Annotates this node and automatically add the import
	/// @param clazz the class of the annotation
	/// @return the {@link NormalAnnotationExpr} added
	fn add_and_get_annotation(&self, clazz: &java::lang::Class) -> crate::com::github::javaparser::ast::expr::normal_annotation_expr::NormalAnnotationExpr {
		self.try_add_import_to_parent_compilation_unit(clazz);
		return self.add_and_get_annotation(&clazz.getSimpleName());
	}

	/// Annotates this with a marker annotation
	/// @param name the name of the annotation
	/// @return this
	fn add_marker_annotation(&self, name: &java::lang::String) -> N {
		let marker_annotation_expr: MarkerAnnotationExpr = MarkerAnnotationExpr::new(&crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_name(name));
		self.add_annotation(marker_annotation_expr);
		return self as N;
	}

	/// Annotates this with a marker annotation and automatically add the import
	/// @param clazz the class of the annotation
	/// @return this
	fn add_marker_annotation(&self, clazz: &java::lang::Class) -> N {
		self.try_add_import_to_parent_compilation_unit(clazz);
		return self.add_marker_annotation(&clazz.getSimpleName());
	}

	/// Annotates this with a single member annotation
	/// @param name the name of the annotation
	/// @param expression the part between ()
	/// @return this
	fn add_single_member_annotation(&self, name: &java::lang::String, expression: &crate::com::github::javaparser::ast::expr::expression::Expression) -> N {
		let single_member_annotation_expr: SingleMemberAnnotationExpr = SingleMemberAnnotationExpr::new(&crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_name(name), expression);
		return self.add_annotation(single_member_annotation_expr);
	}

	/// Annotates this with a single member annotation
	/// @param clazz the class of the annotation
	/// @param expression the part between ()
	/// @return this
	fn add_single_member_annotation(&self, clazz: &java::lang::Class, expression: &crate::com::github::javaparser::ast::expr::expression::Expression) -> N {
		self.try_add_import_to_parent_compilation_unit(clazz);
		return self.add_single_member_annotation(&clazz.getSimpleName(), expression);
	}

	/// Annotates this with a single member annotation
	/// @param name the name of the annotation
	/// @param value the value, don't forget to add \"\" for a string value
	/// @return this
	fn add_single_member_annotation(&self, name: &java::lang::String, value: &java::lang::String) -> N {
		return self.add_single_member_annotation(name, &crate::com::github::javaparser::static_java_parser::StaticJavaParser::parse_expression(value));
	}

	/// Annotates this with a single member annotation and automatically add the import
	/// @param clazz the class of the annotation
	/// @param value the value, don't forget to add \"\" for a string value
	/// @return this
	fn add_single_member_annotation(&self, clazz: &java::lang::Class, value: &java::lang::String) -> N {
		self.try_add_import_to_parent_compilation_unit(clazz);
		return self.add_single_member_annotation(&clazz.getSimpleName(), value);
	}

	/// Check whether an annotation with this name is present on this element
	/// @param annotationName the name of the annotation
	/// @return true if found, false if not
	fn is_annotation_present(&self, annotation_name: &java::lang::String) -> bool {
		return self.get_annotations().stream().anyMatch(|a| a.get_name().get_identifier().equals(annotation_name));
	}

	/// Check whether an annotation with this class is present on this element
	/// @param annotationClass the class of the annotation
	/// @return true if found, false if not
	fn is_annotation_present(&self, annotation_class: &java::lang::Class) -> bool {
		return self.is_annotation_present(&annotation_class.getSimpleName());
	}

	/// Try to find an annotation by its name
	/// @param annotationName the name of the annotation
	fn get_annotation_by_name(&self, annotation_name: &java::lang::String) -> java::util::Optional {
		return self.get_annotations().stream().filter(|a| a.get_name().get_identifier().equals(annotation_name)).findFirst();
	}

	/// Try to find an annotation by its class
	/// @param annotationClass the class of the annotation
	fn get_annotation_by_class(&self, annotation_class: &java::lang::Class) -> java::util::Optional {
		return self.get_annotation_by_name(&annotation_class.getSimpleName());
	}
}