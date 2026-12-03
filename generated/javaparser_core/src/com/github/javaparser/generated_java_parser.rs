/*
 * Copyright (C) 2007-2010 Júlio Vilmar Gesser.
 * Copyright (C) 2011, 2013-2026 The JavaParser Team.
 *
 * This file is part of JavaParser.
 *
 * JavaParser can be used either under the terms of
 * a) the GNU Lesser General Public License as published by
 *     the Free Software Foundation, either version 3 of the License, or
 *     (at your option) any later version.
 * b) the terms of the Apache License
 *
 * You should have received a copy of both licenses in LICENCE.LGPL and
 * LICENCE.APACHE. Please refer to those files for details.
 *
 * JavaParser is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU Lesser General Public License for more details.
 */

use java::io;
use java::util;
use crate::com::github::javaparser::ast;
use crate::com::github::javaparser::ast::body;
use crate::com::github::javaparser::ast::comments;
use crate::com::github::javaparser::ast::modules;
use crate::com::github::javaparser::ast::expr;
use crate::com::github::javaparser::ast::stmt;
use crate::com::github::javaparser::ast::r#type;
use crate::com::github::javaparser::utils;
use crate::com::github::javaparser::java_token::JavaToken::INVALID;
use crate::com::github::javaparser::ast::node::Parsedness::UNPARSABLE;
use crate::com::github::javaparser::utils::utils::Utils::*;
use crate::com::github::javaparser::ast::node_list::NodeList::*;
use crate::com::github::javaparser::generated_java_parser::GeneratedJavaParser::*;
use crate::com::github::javaparser::range::Range::*;
use crate::com::github::javaparser::position::Position::*;
use crate::com::github::javaparser::ast::r#type::array_type::ArrayType::*;
use crate::com::github::javaparser::generated_java_parser_token_manager_base::GeneratedJavaParserTokenManagerBase::*;
use crate::com::github::javaparser::ast::stmt::switch_entry::Type::*;

trait GeneratedJavaParser: GeneratedJavaParserBase {
	/* Returns the last matched token */
	fn get_current_token(&self) -> crate::com::github::javaparser::token::Token;
	/* Changes the amount by which the horizontal position is increased when a tab character is encountered.
	        One by default.*/
	fn set_tab_size(&mut self, size: i32);
	fn compilation_unit(&mut self) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit;
	/// Parses a compact class member (JEP 512) - either a method or field at the top level.
	/// This is used when parsing compact source files with implicit classes.
	fn compact_class_member(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-7.html#jls-7.4.1
	/// <pre>{@code
	/// PackageDeclaration:
	/// {PackageModifier} package Identifier {. Identifier} ;
	/// PackageModifier:
	/// Annotation
	/// }</pre>
	fn package_declaration(&mut self) -> crate::com::github::javaparser::ast::package_declaration::PackageDeclaration;
	/// Import declaration types are not differentiated in the class hierarchy.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-7.html#jls-7.5
	/// <pre>{@code
	/// ImportDeclaration:
	/// SingleTypeImportDeclaration
	/// TypeImportOnDemandDeclaration
	/// SingleStaticImportDeclaration
	/// StaticImportOnDemandDeclaration
	/// }</pre>
	/// Note that the JLS terminology "On Demand" and JavaParser terminology "Asterisk" are equivalent
	/// <pre>{@code
	/// SingleTypeImportDeclaration:
	/// import TypeName ;
	/// TypeImportOnDemandDeclaration:
	/// import PackageOrTypeName . * ;
	/// SingleStaticImportDeclaration:
	/// import static TypeName . Identifier ;
	/// StaticImportOnDemandDeclaration:
	/// import static TypeName . * ;
	/// }</pre>
	fn import_declaration(&mut self) -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration;
	/*
	 * Modifiers. We match all modifiers in a single rule to reduce the chances of
	 * syntax errors for simple modifier mistakes. It will also enable us to give
	 * better error messages.
	 * Class Modifiers: https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.1.1
	 * <pre>{@code
	 *     ClassModifier:
	 *         (one of)
	 *         Annotation public protected private
	 *         abstract static final strictfp
	 * }</pre>
	 * Field Modifiers: https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.3.1
	 * <pre>{@code
	 *     FieldModifier:
	 *         (one of)
	 *         Annotation public protected private
	 *         static final transient volatile
	 * }</pre>
	 * Method Modifiers: https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.4.3
	 * <pre>{@code
	 *     MethodModifier:
	 *         (one of)
	 *         Annotation public protected private
	 *         abstract static final synchronized native strictfp
	 * }</pre>
	 * Constructor Modifiers: https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.8.3
	 * <pre>{@code
	 *     ConstructorModifier:
	 *         (one of)
	 *         Annotation public protected private
	 * }</pre>
	 */
	fn modifiers(&mut self) -> crate::com::github::javaparser::modifier_holder::ModifierHolder;
	/*
	 * Declaration syntax follows.
	 */
	/// <strong>
	/// Note that this grammar is deliberately permissive. As a result, this grammar allows any combinations of
	/// class/interface and extends/implements (e.g. an interface implementing an interface).
	/// </strong>
	/// Validations of these combinations are handled at the same time as validating language features used.
	/// Also note that JavaParser handles the hierarchy/specialisations of classes, interfaces, and enums differently to the JLS.
	/// <ul>
	/// <li>This {@code ClassOrInterfaceDeclaration} refers to the {@code NormalClassDeclaration} and {@code NormalInterfaceDeclaration},</li>
	/// <li>while {@code AnnotationTypeDeclaration}, {@code EnumDeclaration}, and {@code RecordDeclaration} are handled separately within this grammar.</li>
	/// </ul>
	/// https://docs.oracle.com/javase/specs/jls/se17/html/jls-8.html#jls-8.1
	/// <pre>{@code
	/// ClassDeclaration:
	/// NormalClassDeclaration
	/// EnumDeclaration
	/// RecordDeclaration
	/// NormalClassDeclaration:
	/// {ClassModifier} class TypeIdentifier [TypeParameters] [Superclass] [Superinterfaces] ClassBody
	/// }</pre>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.1
	/// <pre>{@code
	/// InterfaceDeclaration:
	/// NormalInterfaceDeclaration
	/// AnnotationTypeDeclaration
	/// NormalInterfaceDeclaration:
	/// {InterfaceModifier} interface TypeIdentifier [TypeParameters] [ExtendsInterfaces] InterfaceBody
	/// }</pre>
	fn class_or_interface_declaration(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration;
	/// https://docs.oracle.com/javase/specs/jls/se17/html/jls-8.html#jls-8.10
	/// <pre>{@code
	/// RecordDeclaration:
	/// {ClassModifier} `record` TypeIdentifier [TypeParameters]
	/// RecordHeader [ClassImplements] RecordBody
	/// RecordHeader:
	/// `(` [RecordComponentList] `)`
	/// RecordComponentList:
	/// RecordComponent { `,` RecordComponent}
	/// RecordComponent:
	/// {RecordComponentModifier} UnannType Identifier
	/// VariableArityRecordComponent
	/// VariableArityRecordComponent:
	/// {RecordComponentModifier} UnannType {Annotation} `...` Identifier
	/// RecordComponentModifier:
	/// Annotation
	/// RecordBody:
	/// `{` {RecordBodyDeclaration} `}`
	/// RecordBodyDeclaration:
	/// ClassBodyDeclaration
	/// CompactConstructorDeclaration
	/// CompactConstructorDeclaration:
	/// {ConstructorModifier} SimpleTypeName ConstructorBody
	/// }</pre>
	fn record_declaration(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.1.4
	/// <pre>{@code
	/// Superclass:
	/// extends ClassType
	/// }</pre>
	/// For convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.3
	/// <pre>{@code
	/// ClassOrInterfaceType:
	/// ClassType
	/// InterfaceType
	/// ClassType:
	/// {Annotation} TypeIdentifier [TypeArguments]
	/// PackageName . {Annotation} TypeIdentifier [TypeArguments]
	/// ClassOrInterfaceType . {Annotation} TypeIdentifier [TypeArguments]
	/// InterfaceType:
	/// ClassType
	/// }</pre>
	fn extends_list(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.1.5
	/// <pre>{@code
	/// Superinterfaces:
	/// implements InterfaceTypeList
	/// InterfaceTypeList:
	/// InterfaceType {, InterfaceType}
	/// }</pre>
	/// For convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.3
	/// <pre>{@code
	/// ClassOrInterfaceType:
	/// ClassType
	/// InterfaceType
	/// ClassType:
	/// {Annotation} TypeIdentifier [TypeArguments]
	/// PackageName . {Annotation} TypeIdentifier [TypeArguments]
	/// ClassOrInterfaceType . {Annotation} TypeIdentifier [TypeArguments]
	/// InterfaceType:
	/// ClassType
	/// }</pre>
	fn implements_list(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.1.5
	/// <pre>{@code
	/// ClassPermits:
	/// permits TypeName {, TypeName}
	/// }</pre>
	/// For convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.3
	/// <pre>{@code
	/// ClassOrInterfaceType:
	/// ClassType
	/// InterfaceType
	/// ClassType:
	/// {Annotation} TypeIdentifier [TypeArguments]
	/// PackageName . {Annotation} TypeIdentifier [TypeArguments]
	/// ClassOrInterfaceType . {Annotation} TypeIdentifier [TypeArguments]
	/// InterfaceType:
	/// ClassType
	/// }</pre>
	fn permits_list(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.9
	/// <pre>{@code
	/// EnumDeclaration:
	/// {ClassModifier} enum TypeIdentifier [Superinterfaces] EnumBody
	/// }</pre>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.9.1
	/// <pre>{@code
	/// EnumBody:
	/// { [EnumConstantList] [,] [EnumBodyDeclarations] }
	/// EnumConstantList:
	/// EnumConstant {, EnumConstant}
	/// EnumConstant:
	/// {EnumConstantModifier} Identifier [( [ArgumentList] )] [ClassBody]
	/// EnumConstantModifier:
	/// Annotation
	/// }</pre>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.9.2
	/// <pre>{@code
	/// EnumBodyDeclarations:
	/// ; {ClassBodyDeclaration}
	/// }</pre>
	fn enum_declaration(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration;
	/// Note that the {@code EnumConstantModifier} is defined as an {@code Annotation}.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.9.1
	/// <pre>{@code
	/// EnumConstant:
	/// {EnumConstantModifier} Identifier [( [ArgumentList] )] [ClassBody]
	/// EnumConstantModifier:
	/// Annotation
	/// }</pre>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.9.2
	/// <pre>{@code
	/// EnumBodyDeclarations:
	/// ; {ClassBodyDeclaration}
	/// }</pre>
	fn enum_constant_declaration(&mut self) -> crate::com::github::javaparser::ast::body::enum_constant_declaration::EnumConstantDeclaration;
	/// If the list inside the returned RangedList is null, there are no brackets.
	/// If it is empty, there are brackets, but nothing is in them <>.
	/// The normal case is that it contains TypeParameters, like <A, B, C>.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.1.2
	/// <pre>{@code
	/// TypeParameters:
	/// < TypeParameterList >
	/// TypeParameterList:
	/// TypeParameter {, TypeParameter}
	/// }</pre>
	/// For Convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.4
	/// <pre>{@code
	/// TypeParameter:
	/// {TypeParameterModifier} TypeIdentifier [TypeBound]
	/// TypeParameterModifier:
	/// Annotation
	/// TypeBound:
	/// extends TypeVariable
	/// extends ClassOrInterfaceType {AdditionalBound}
	/// AdditionalBound:
	/// & InterfaceType
	/// }</pre>
	fn type_parameters(&mut self) -> crate::com::github::javaparser::ranged_list::RangedList;
	/// Note that the {@code TypeParameterModifier} is defined as an {@code Annotation}.
	/// Note that the annotations are passed as a parameter to this grammar entry.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.4
	/// <pre>{@code
	/// TypeParameter:
	/// {TypeParameterModifier} TypeIdentifier [TypeBound]
	/// TypeParameterModifier:
	/// Annotation
	/// TypeBound:
	/// extends TypeVariable
	/// extends ClassOrInterfaceType {AdditionalBound}
	/// AdditionalBound:
	/// & InterfaceType
	/// }</pre>
	fn type_parameter(&mut self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::type_parameter::TypeParameter;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.4
	/// <pre>{@code
	/// TypeBound:
	/// extends TypeVariable
	/// extends ClassOrInterfaceType {AdditionalBound}
	/// AdditionalBound:
	/// & InterfaceType
	/// }</pre>
	/// For Convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.3
	/// <pre>{@code
	/// ClassOrInterfaceType:
	/// ClassType
	/// InterfaceType
	/// ClassType:
	/// {Annotation} TypeIdentifier [TypeArguments]
	/// PackageName . {Annotation} TypeIdentifier [TypeArguments]
	/// ClassOrInterfaceType . {Annotation} TypeIdentifier [TypeArguments]
	/// InterfaceType:
	/// ClassType
	/// TypeVariable:
	/// {Annotation} TypeIdentifier
	/// }</pre>
	fn type_bound(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.1.6
	/// <pre>{@code
	/// ClassBody:
	/// { {ClassBodyDeclaration} }
	/// ClassBodyDeclaration:
	/// ClassMemberDeclaration
	/// InstanceInitializer
	/// StaticInitializer
	/// ConstructorDeclaration
	/// ClassMemberDeclaration:
	/// FieldDeclaration
	/// MethodDeclaration
	/// ClassDeclaration
	/// InterfaceDeclaration
	/// ;
	/// }</pre>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.1.4
	/// <pre>{@code
	/// InterfaceBody:
	/// { {InterfaceMemberDeclaration} }
	/// InterfaceMemberDeclaration:
	/// ConstantDeclaration
	/// InterfaceMethodDeclaration
	/// ClassDeclaration
	/// InterfaceDeclaration
	/// ;
	/// }</pre>
	fn class_or_interface_body(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// Everything that can go into a "regular" class or interface declaration,
	/// can also (usually) be included within a record.
	/// Exceptions to this are handled within the validators.
	/// Note: This is HEAVILY based on ClassOrInterfaceBody() and ClassOrInterfaceBodyDeclaration(),
	/// and there may be some scope/potential to optimise this and merge some parts together.
	/// https://docs.oracle.com/javase/specs/jls/se16/html/jls-8.html#jls-8.10.2
	fn record_body(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// Almost identical to ClassOrInterfaceBodyDeclaration, but:
	/// - with a CompactConstructorDeclaration
	/// As a result, there may be some scope/potential to optimize this and merge some parts together.
	/// https://docs.oracle.com/javase/specs/jls/se16/html/jls-8.html#jls-8.10.2
	/// <pre>{@code
	/// RecordBody:
	/// { {RecordBodyDeclaration} }
	/// RecordBodyDeclaration:
	/// ClassBodyDeclaration
	/// CompactConstructorDeclaration
	/// }</pre>
	/// For convenience:
	/// https://docs.oracle.com/javase/specs/jls/se16/html/jls-8.html#jls-8.10.2
	/// <pre>{@code
	/// ClassBodyDeclaration:
	/// ClassMemberDeclaration
	/// InstanceInitializer
	/// StaticInitializer
	/// ConstructorDeclaration
	/// ClassMemberDeclaration:
	/// FieldDeclaration
	/// MethodDeclaration
	/// ClassDeclaration
	/// InterfaceDeclaration
	/// ;
	/// }</pre>
	fn record_body_declaration(&mut self) -> crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration;
	/// https://openjdk.java.net/jeps/359#Grammar
	/// <pre>{@code
	/// CompactConstructorDeclaration:
	/// {Annotation} {ConstructorModifier} [TypeParameters] SimpleTypeName
	/// [Throws] ConstructorBody
	/// }</pre>
	fn compact_constructor_declaration(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::body::compact_constructor_declaration::CompactConstructorDeclaration;
	/// Note that {@code ClassDeclaration} and {@code InterfaceDeclaration} (in the JLS) include enum and annotation declarations.
	/// Note that {@code InstanceInitializer} and {@code StaticInitializer} are treated as an {@code Initializer} with an
	/// optional {@code static} modifier in JavaParser.
	/// TODO: Investigate the {@code ClassBodyDeclaration} parts existing within an interface - is permitting this a potential problem?
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.1.6
	/// <pre>{@code
	/// ClassBody:
	/// { {ClassBodyDeclaration} }
	/// ClassBodyDeclaration:
	/// ClassMemberDeclaration
	/// InstanceInitializer
	/// StaticInitializer
	/// ConstructorDeclaration
	/// ClassMemberDeclaration:
	/// FieldDeclaration
	/// MethodDeclaration
	/// ClassDeclaration
	/// InterfaceDeclaration
	/// ;
	/// }</pre>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.1.4
	/// <pre>{@code
	/// InterfaceBody:
	/// { {InterfaceMemberDeclaration} }
	/// InterfaceMemberDeclaration:
	/// ConstantDeclaration
	/// InterfaceMethodDeclaration
	/// ClassDeclaration
	/// InterfaceDeclaration
	/// ;
	/// }</pre>
	fn class_or_interface_body_declaration(&mut self) -> crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.3
	/// <pre>{@code
	/// FieldDeclaration:
	/// {FieldModifier} UnannType VariableDeclaratorList ;
	/// VariableDeclaratorList:
	/// VariableDeclarator {, VariableDeclarator}
	/// VariableDeclarator:
	/// VariableDeclaratorId [= VariableInitializer]
	/// VariableDeclaratorId:
	/// Identifier [Dims]
	/// VariableInitializer:
	/// Expression
	/// ArrayInitializer
	/// }</pre>
	fn field_declaration(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.3
	/// <pre>{@code
	/// VariableDeclarator:
	/// VariableDeclaratorId [= VariableInitializer]
	/// VariableDeclaratorId:
	/// Identifier [Dims]
	/// VariableInitializer:
	/// Expression
	/// ArrayInitializer
	/// }</pre>
	fn variable_declarator(&mut self, partial_type: &crate::com::github::javaparser::ast::r#type::r#type::Type) -> crate::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.3
	/// <pre>{@code
	/// VariableDeclaratorId:
	/// Identifier [Dims]
	/// }</pre>
	/// For convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-3.html#jls-Identifier
	/// <pre>{@code
	/// Identifier:
	/// IdentifierChars but not a Keyword or BooleanLiteral or NullLiteral
	/// IdentifierChars:
	/// JavaLetter {JavaLetterOrDigit}
	/// JavaLetter:
	/// any Unicode character that is a "Java letter"
	/// JavaLetterOrDigit:
	/// any Unicode character that is a "Java letter-or-digit"
	/// }</pre>
	/// For convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-Dims
	/// <pre>{@code
	/// Dims:
	/// {Annotation} [ ] {{Annotation} [ ]}
	/// }</pre>
	fn variable_declarator_id(&mut self) -> crate::com::github::javaparser::utils::pair::Pair;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.3
	/// <pre>{@code
	/// VariableInitializer:
	/// Expression
	/// ArrayInitializer
	/// }</pre>
	fn variable_initializer(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// An array initializer is written as a comma-separated list of expressions, enclosed by braces { and }.
	/// A trailing comma may appear after the last expression in an array initializer and is ignored.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-10.html#jls-10.6
	/// <pre>{@code
	/// ArrayInitializer:
	/// { [VariableInitializerList] [,] }
	/// VariableInitializerList:
	/// VariableInitializer {, VariableInitializer}
	/// }</pre>
	/// <pre>{@code
	/// VariableInitializer:
	/// Expression
	/// ArrayInitializer
	/// }</pre>
	fn array_initializer(&mut self) -> crate::com::github::javaparser::ast::expr::array_initializer_expr::ArrayInitializerExpr;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.4
	/// <pre>{@code
	/// MethodDeclaration:
	/// {MethodModifier} MethodHeader MethodBody
	/// MethodHeader:
	/// Result MethodDeclarator [Throws]
	/// TypeParameters {Annotation} Result MethodDeclarator [Throws]
	/// MethodDeclarator:
	/// Identifier ( [ReceiverParameter ,] [FormalParameterList] ) [Dims]
	/// ReceiverParameter:
	/// {Annotation} UnannType [Identifier .] this
	/// }</pre>
	fn method_declaration(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::body::method_declaration::MethodDeclaration;
	// TODO: JLS Has type and unannotated type, while JavaParser has type and annotated type.
	fn annotated_reference_type(&mut self) -> crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType;
	// TODO: JLS Has type and unannotated type, while JavaParser has type and annotated type.
	fn annotated_type(&mut self) -> crate::com::github::javaparser::ast::r#type::r#type::Type;
	/// The JLS refers to parameters as {@code FormalParameter}.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.4.1
	/// <pre>{@code
	/// FormalParameterList:
	/// FormalParameter {, FormalParameter}
	/// FormalParameter:
	/// {VariableModifier} UnannType VariableDeclaratorId
	/// VariableArityParameter
	/// VariableArityParameter:
	/// {VariableModifier} UnannType {Annotation} ... Identifier
	/// VariableModifier:
	/// Annotation
	/// final
	/// }</pre>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.4
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-ReceiverParameter
	/// <pre>{@code
	/// MethodDeclarator:
	/// Identifier ( [ReceiverParameter ,] [FormalParameterList] ) [Dims]
	/// ReceiverParameter:
	/// {Annotation} UnannType [Identifier .] this
	/// }</pre>
	fn parameters(&mut self) -> crate::com::github::javaparser::utils::pair::Pair;
	/// Note: Similar, but not identical to, {@code FormalParameter}.
	/// Note: Distinction between {@code LambdaParameters} and {@code InferredLambdaParameters} is presence of types.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.27.1
	/// <pre>{@code
	/// LambdaParameters:
	/// ( [LambdaParameterList] )
	/// Identifier
	/// LambdaParameterList:
	/// LambdaParameter {, LambdaParameter}
	/// Identifier {, Identifier}
	/// LambdaParameter:
	/// {VariableModifier} LambdaParameterType VariableDeclaratorId
	/// VariableArityParameter
	/// LambdaParameterType:
	/// UnannType
	/// var
	/// }</pre>
	/// For Convenience:
	/// <pre>{@code
	/// VariableArityParameter:
	/// {VariableModifier} UnannType {Annotation} ... Identifier
	/// VariableModifier:
	/// Annotation
	/// final
	/// VariableDeclaratorId:
	/// Identifier [Dims]
	/// Dims:
	/// {Annotation} [ ] {{Annotation} [ ]}
	/// }</pre>
	fn lambda_parameters(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// Note: Similar, but not identical to, {@code FormalParameter}.
	/// Note: Distinction between {@code LambdaParameters} and {@code InferredLambdaParameters} is presence of types.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.27.1
	/// <pre>{@code
	/// LambdaParameters:
	/// ( [LambdaParameterList] )
	/// Identifier
	/// LambdaParameterList:
	/// LambdaParameter {, LambdaParameter}
	/// Identifier {, Identifier}
	/// LambdaParameter:
	/// {VariableModifier} LambdaParameterType VariableDeclaratorId
	/// VariableArityParameter
	/// LambdaParameterType:
	/// UnannType
	/// var
	/// }</pre>
	/// For Convenience:
	/// <pre>{@code
	/// VariableArityParameter:
	/// {VariableModifier} UnannType {Annotation} ... Identifier
	/// VariableModifier:
	/// Annotation
	/// final
	/// VariableDeclaratorId:
	/// Identifier [Dims]
	/// Dims:
	/// {Annotation} [ ] {{Annotation} [ ]}
	/// }</pre>
	fn inferred_lambda_parameters(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.4.1
	/// <pre>{@code
	/// FormalParameter:
	/// {VariableModifier} UnannType VariableDeclaratorId
	/// VariableArityParameter
	/// VariableArityParameter:
	/// {VariableModifier} UnannType {Annotation} ... Identifier
	/// VariableModifier:
	/// Annotation
	/// final
	/// }</pre>
	fn parameter(&mut self) -> crate::com::github::javaparser::ast::body::parameter::Parameter;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.4
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-ReceiverParameter
	/// <pre>{@code
	/// MethodDeclarator:
	/// Identifier ( [ReceiverParameter ,] [FormalParameterList] ) [Dims]
	/// ReceiverParameter:
	/// {Annotation} UnannType [Identifier .] this
	/// }</pre>
	fn receiver_parameter(&mut self) -> crate::com::github::javaparser::ast::body::receiver_parameter::ReceiverParameter;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.4
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-ReceiverParameter
	/// <pre>{@code
	/// MethodDeclarator:
	/// Identifier ( [ReceiverParameter ,] [FormalParameterList] ) [Dims]
	/// ReceiverParameter:
	/// {Annotation} UnannType [Identifier .] this
	/// }</pre>
	fn receiver_parameter_id(&mut self) -> crate::com::github::javaparser::ast::expr::name::Name;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.8
	/// <pre>{@code
	/// ConstructorDeclaration:
	/// {ConstructorModifier} ConstructorDeclarator [Throws] ConstructorBody
	/// ConstructorDeclarator:
	/// [TypeParameters] SimpleTypeName ( [ReceiverParameter ,] [FormalParameterList] )
	/// SimpleTypeName:
	/// TypeIdentifier
	/// }</pre>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.8.7
	/// https://docs.oracle.com/javase/specs/jls/se25/html/jls-8.html#jls-ConstructorBody
	/// <pre>{@code
	/// ConstructorBody:
	/// { [BlockStatements] ConstructorInvocation [BlockStatements] }
	/// { [BlockStatements] }
	/// }</pre>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.8.7.1
	/// <pre>{@code
	/// ExplicitConstructorInvocation:
	/// [TypeArguments] this ( [ArgumentList] ) ;
	/// [TypeArguments] super ( [ArgumentList] ) ;
	/// ExpressionName . [TypeArguments] super ( [ArgumentList] ) ;
	/// Primary . [TypeArguments] super ( [ArgumentList] ) ;
	/// }</pre>
	fn constructor_declaration(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.8.7.1
	/// <pre>{@code
	/// ExplicitConstructorInvocation:
	/// [TypeArguments] this ( [ArgumentList] ) ;
	/// [TypeArguments] super ( [ArgumentList] ) ;
	/// ExpressionName . [TypeArguments] super ( [ArgumentList] ) ;
	/// Primary . [TypeArguments] super ( [ArgumentList] ) ;
	/// }</pre>
	/// The same, but aligned on {@code super}, to emphasise how this grammar relates:
	/// <pre>{@code
	/// ExplicitConstructorInvocation:
	/// [TypeArguments] this ( [ArgumentList] ) ;
	/// [TypeArguments] super ( [ArgumentList] ) ;
	/// ExpressionName . [TypeArguments] super ( [ArgumentList] ) ;
	/// Primary . [TypeArguments] super ( [ArgumentList] ) ;
	/// }</pre>
	fn explicit_constructor_invocation(&mut self) -> crate::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.5
	/// <pre>{@code
	/// Statement:
	/// StatementWithoutTrailingSubstatement
	/// LabeledStatement
	/// IfThenStatement
	/// IfThenElseStatement
	/// WhileStatement
	/// ForStatement
	/// StatementNoShortIf:
	/// StatementWithoutTrailingSubstatement
	/// LabeledStatementNoShortIf
	/// IfThenElseStatementNoShortIf
	/// WhileStatementNoShortIf
	/// ForStatementNoShortIf
	/// StatementWithoutTrailingSubstatement:
	/// Block
	/// EmptyStatement
	/// ExpressionStatement
	/// AssertStatement
	/// SwitchStatement
	/// DoStatement
	/// BreakStatement
	/// ContinueStatement
	/// ReturnStatement
	/// SynchronizedStatement
	/// ThrowStatement
	/// TryStatement
	/// YieldStatement
	/// }</pre>
	fn statements(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.6
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.
	/// <pre>{@code
	/// InstanceInitializer:
	/// Block
	/// }</pre>
	/// <pre>{@code
	/// StaticInitializer:
	/// static Block
	/// }</pre>
	fn initializer_declaration(&mut self) -> crate::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration;
	/*
	 * Type, name and expression syntax follows.
	 */
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.1
	/// <pre>{@code
	/// Type:
	/// PrimitiveType
	/// ReferenceType
	/// }<pre>
	fn r#type(&mut self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::r#type::Type;
	/// // TODO: JLS Has type and unannotated type, while JavaParser has type and annotated type.
	/// Note that an array of primitives is considered a reference type.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.1
	/// <pre>{@code
	/// ReferenceType:
	/// ClassOrInterfaceType
	/// TypeVariable
	/// ArrayType
	/// ClassOrInterfaceType:
	/// ClassType
	/// InterfaceType
	/// ClassType:
	/// {Annotation} TypeIdentifier [TypeArguments]
	/// PackageName . {Annotation} TypeIdentifier [TypeArguments]
	/// ClassOrInterfaceType . {Annotation} TypeIdentifier [TypeArguments]
	/// InterfaceType:
	/// ClassType
	/// TypeVariable:
	/// {Annotation} TypeIdentifier
	/// ArrayType:
	/// PrimitiveType Dims
	/// ClassOrInterfaceType Dims
	/// TypeVariable Dims
	/// Dims:
	/// {Annotation} [ ] {{Annotation} [ ]}
	/// }<pre>
	fn reference_type(&mut self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType;
	/// Array bracket pairs is referred to as {@code Dims} within the JLS.
	/// <pre>{@code
	/// Dims:
	/// {Annotation} [ ] {{Annotation} [ ]}
	/// }</pre>
	fn array_bracket_pair(&mut self, origin: &crate::com::github::javaparser::ast::r#type::array_type::Origin) -> crate::com::github::javaparser::ast::r#type::array_type::ArrayBracketPair;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.9
	/// <blockquote>
	/// An intersection type takes the form T1 & ... & Tn (n > 0), where Ti (1 ≤ i ≤ n) are types.
	/// </blockquote>
	fn intersection_type(&mut self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::intersection_type::IntersectionType;
	// TODO: JLS Has type and unannotated type, while JavaParser has type and annotated type.
	fn annotated_class_or_interface_type(&mut self) -> crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
	// TODO: JLS Has type and unannotated type, while JavaParser has type and annotated type.
	fn class_or_interface_type(&mut self, first_annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.5.1
	/// <pre>{@code
	/// TypeArguments:
	/// < TypeArgumentList >
	/// TypeArgumentList:
	/// TypeArgument {, TypeArgument}
	/// TypeArgument:
	/// ReferenceType
	/// Wildcard
	/// }<pre>
	fn type_arguments(&mut self) -> crate::com::github::javaparser::ranged_list::RangedList;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.5.1
	/// <pre>{@code
	/// TypeArguments:
	/// < TypeArgumentList >
	/// TypeArgumentList:
	/// TypeArgument {, TypeArgument}
	/// TypeArgument:
	/// ReferenceType
	/// Wildcard
	/// }<pre>
	fn type_argument(&mut self) -> crate::com::github::javaparser::ast::r#type::r#type::Type;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.5.1
	/// <pre>{@code
	/// Wildcard:
	/// {Annotation} ? [WildcardBounds]
	/// WildcardBounds:
	/// extends ReferenceType
	/// super ReferenceType
	/// }<pre>
	fn wildcard(&mut self, first_annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType;
	/// Note that {@code char} and {@code byte} are treated as an {@code IntegralType}, which is a subtype of {@code NumericType}.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.2
	/// <pre>{@code
	/// PrimitiveType:
	/// {Annotation} NumericType
	/// {Annotation} boolean
	/// NumericType:
	/// IntegralType
	/// FloatingPointType
	/// IntegralType:
	/// (one of)
	/// byte short int long char
	/// FloatingPointType:
	/// (one of)
	/// float double
	/// }<pre>
	fn primitive_type(&mut self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::primitive_type::PrimitiveType;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.4.5
	/// <pre>{@code
	/// Result:
	/// UnannType
	/// void
	/// }<pre>
	fn result_type(&mut self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::r#type::Type;
	/// A {@code SimpleName} is just an identifier.
	/// A {@code Name} can be a {@code SimpleName} or a {@code SimpleName} with qualifiers (e.g. a class or object reference).
	/// Note that no disambiguation is made as to exactly what type of name it is - e.g. whether it is a package, subclass, or field. That happens within JavaParser, rather than the grammar.
	fn name(&mut self) -> crate::com::github::javaparser::ast::expr::name::Name;
	/// A {@code SimpleName} is just an identifier.
	/// A {@code Name} can be a {@code SimpleName} or a {@code SimpleName} with qualifiers (e.g. a class or object reference).
	/// Note that no disambiguation is made as to exactly what type of name it is - e.g. whether it is a package, subclass, or field. That happens within JavaParser, rather than the grammar.
	fn simple_name(&mut self) -> crate::com::github::javaparser::ast::expr::simple_name::SimpleName;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-3.html#jls-3.8
	/// <pre>{@code
	/// Identifier:
	/// IdentifierChars but not a Keyword or BooleanLiteral or NullLiteral
	/// IdentifierChars:
	/// JavaLetter {JavaLetterOrDigit}
	/// JavaLetter:
	/// any Unicode character that is a "Java letter"
	/// }</pre>
	/// For Convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-3.html#jls-3.9
	/// <blockquote>
	/// 51 character sequences, formed from ASCII letters, are reserved for use as keywords and cannot be used as identifiers (§3.8).
	/// </blockquote>
	/// <pre>{@code
	/// Keyword:
	/// (one of)
	/// abstract   continue   for          new         switch
	/// assert     default    if           package     synchronized
	/// boolean    do         goto         private     this
	/// break      double     implements   protected   throw
	/// byte       else       import       public      throws
	/// case       enum       instanceof   return      transient
	/// catch      extends    int          short       try
	/// char       final      interface    static      void
	/// class      finally    long         strictfp    volatile
	/// const      float      native       super       while
	/// _ (underscore)
	/// }</pre>
	fn identifier(&mut self) -> java::lang::String;
	/*
	 * Expression syntax follows.
	 */
	fn expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.26
	/// <pre>{@code
	/// AssignmentExpression:
	/// ConditionalExpression
	/// Assignment
	/// Assignment:
	/// LeftHandSide AssignmentOperator Expression
	/// LeftHandSide:
	/// ExpressionName
	/// FieldAccess
	/// ArrayAccess
	/// AssignmentOperator:
	/// (one of)
	/// =  *=  /=  %=  +=  -=  <<=  >>=  >>>=  &=  ^=  |=
	/// }<pre>
	fn assignment_operator(&mut self) -> crate::com::github::javaparser::ast::expr::assign_expr::Operator;
	/// // TODO: Examine further re: missing(?) {@code LambdaExpression} or whether it is permissive enough to include it.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.25
	/// <pre>{@code
	/// ConditionalExpression:
	/// ConditionalOrExpression
	/// ConditionalOrExpression ? Expression : ConditionalExpression
	/// ConditionalOrExpression ? Expression : LambdaExpression
	/// }<pre>
	fn conditional_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// <strong>
	/// Note subtle distinctions between inclusive and exclusive expressions.
	/// </strong>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.24
	/// <pre>{@code
	/// ConditionalOrExpression:
	/// ConditionalAndExpression
	/// ConditionalOrExpression || ConditionalAndExpression
	/// }<pre>
	fn conditional_or_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// <strong>
	/// Note subtle distinctions between inclusive and exclusive expressions.
	/// </strong>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.23
	/// <pre>{@code
	/// ConditionalAndExpression:
	/// InclusiveOrExpression
	/// ConditionalAndExpression && InclusiveOrExpression
	/// }<pre>
	/// For Convenience:
	/// <pre>{@code
	/// AndExpression:
	/// EqualityExpression
	/// AndExpression & EqualityExpression
	/// ExclusiveOrExpression:
	/// AndExpression
	/// ExclusiveOrExpression ^ AndExpression
	/// InclusiveOrExpression:
	/// ExclusiveOrExpression
	/// InclusiveOrExpression | ExclusiveOrExpression
	/// }<pre>
	fn conditional_and_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// <strong>
	/// Note subtle distinctions between inclusive and exclusive expressions.
	/// </strong>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.22
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-InclusiveOrExpression
	/// <pre>{@code
	/// AndExpression:
	/// EqualityExpression
	/// AndExpression & EqualityExpression
	/// ExclusiveOrExpression:
	/// AndExpression
	/// ExclusiveOrExpression ^ AndExpression
	/// InclusiveOrExpression:
	/// ExclusiveOrExpression
	/// InclusiveOrExpression | ExclusiveOrExpression
	/// }<pre>
	fn inclusive_or_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// <strong>
	/// Note subtle distinctions between inclusive and exclusive expressions.
	/// </strong>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.22
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-ExclusiveOrExpression
	/// <pre>{@code
	/// AndExpression:
	/// EqualityExpression
	/// AndExpression & EqualityExpression
	/// ExclusiveOrExpression:
	/// AndExpression
	/// ExclusiveOrExpression ^ AndExpression
	/// InclusiveOrExpression:
	/// ExclusiveOrExpression
	/// InclusiveOrExpression | ExclusiveOrExpression
	/// }<pre>
	fn exclusive_or_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// <strong>
	/// Note subtle distinctions between inclusive and exclusive expressions.
	/// </strong>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.22
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-AndExpression
	/// <pre>{@code
	/// AndExpression:
	/// EqualityExpression
	/// AndExpression & EqualityExpression
	/// ExclusiveOrExpression:
	/// AndExpression
	/// ExclusiveOrExpression ^ AndExpression
	/// InclusiveOrExpression:
	/// ExclusiveOrExpression
	/// InclusiveOrExpression | ExclusiveOrExpression
	/// }<pre>
	fn and_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// // Note that instanceof is a {@code RelationalExpression} within the JLS, which differs from JavaParser
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.21
	/// <pre>{@code
	/// EqualityExpression:
	/// RelationalExpression
	/// EqualityExpression == RelationalExpression
	/// EqualityExpression != RelationalExpression
	/// }<pre>
	/// For Convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.20
	/// <pre>{@code
	/// RelationalExpression:
	/// ShiftExpression
	/// RelationalExpression < ShiftExpression
	/// RelationalExpression > ShiftExpression
	/// RelationalExpression <= ShiftExpression
	/// RelationalExpression >= ShiftExpression
	/// RelationalExpression instanceof ReferenceType
	/// }<pre>
	fn equality_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// https://docs.oracle.com/javase/specs/jls/se25/html/jls-14.html#jls-14.30
	/// <pre>{@code
	/// Pattern:
	/// TypePattern
	/// RecordPattern
	/// }<pre>
	fn pattern_expression(&mut self) -> crate::com::github::javaparser::ast::expr::pattern_expr::PatternExpr;
	/// https://docs.oracle.com/javase/specs/jls/se25/html/jls-14.html#jls-14.30
	/// https://openjdk.org/jeps/456
	/// <pre>{@code
	/// ComponentPattern:
	/// Pattern
	/// MatchAllPattern
	/// }<pre>
	fn component_pattern_expression(&mut self) -> crate::com::github::javaparser::ast::expr::component_pattern_expr::ComponentPatternExpr;
	/// https://openjdk.java.net/jeps/375
	/// The instanceof grammar is extended accordingly:
	/// <pre>{@code
	/// TypePattern:
	/// LocalVariableDeclaration
	/// }<pre>
	fn type_pattern_expression(&mut self) -> crate::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr;
	/// https://openjdk.org/jeps/440
	/// https://openjdk.org/jeps/456
	/// <pre><code>
	/// RecordPattern:
	/// ReferenceType ( [ComponentPatternList] )
	/// ComponentPatternList:
	/// ComponentPattern {, ComponentPattern }
	/// </code></pre>
	fn record_pattern_expression(&mut self) -> crate::com::github::javaparser::ast::expr::record_pattern_expr::RecordPatternExpr;
	/// https://docs.oracle.com/javase/specs/jls/se25/html/jls-14.html#jls-14.30
	/// https://openjdk.org/jeps/456
	/// <pre>{@code
	/// MatchAllPattern:
	/// _
	/// }<pre>
	fn match_all_pattern_expression(&mut self) -> crate::com::github::javaparser::ast::expr::match_all_pattern_expr::MatchAllPatternExpr;
	/// https://openjdk.org/jeps/440
	/// <pre><code>
	/// PatternList:
	/// Pattern {, Pattern }
	/// </code></pre>
	fn pattern_list(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// // Note that instanceof is a {@code RelationalExpression} within the JLS, which differs from JavaParser
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.20
	/// <pre>{@code
	/// RelationalExpression:
	/// ShiftExpression
	/// RelationalExpression < ShiftExpression
	/// RelationalExpression > ShiftExpression
	/// RelationalExpression <= ShiftExpression
	/// RelationalExpression >= ShiftExpression
	/// RelationalExpression instanceof ReferenceType
	/// }<pre>
	fn instance_of_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// // Note that instanceof is a {@code RelationalExpression} within the JLS, which differs from JavaParser
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.20
	/// <pre>{@code
	/// RelationalExpression:
	/// ShiftExpression
	/// RelationalExpression < ShiftExpression
	/// RelationalExpression > ShiftExpression
	/// RelationalExpression <= ShiftExpression
	/// RelationalExpression >= ShiftExpression
	/// RelationalExpression instanceof ReferenceType
	/// }<pre>
	/// // Note that JDK 13/14 introduce pattern Matching for instanceof
	/// https://openjdk.java.net/jeps/375
	/// The instanceof grammar is extended accordingly:
	/// <pre>{@code
	/// RelationalExpression:
	/// ...
	/// RelationalExpression instanceof ReferenceType
	/// RelationalExpression instanceof Pattern
	/// Pattern:
	/// ReferenceType Identifier
	/// }<pre>
	fn relational_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.19
	/// <pre>{@code
	/// ShiftExpression:
	/// AdditiveExpression
	/// ShiftExpression << AdditiveExpression
	/// ShiftExpression >> AdditiveExpression
	/// ShiftExpression >>> AdditiveExpression
	/// }<pre>
	fn shift_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.18
	/// <pre>{@code
	/// AdditiveExpression:
	/// MultiplicativeExpression
	/// AdditiveExpression + MultiplicativeExpression
	/// AdditiveExpression - MultiplicativeExpression
	/// }<pre>
	fn additive_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.17
	/// <pre>{@code
	/// MultiplicativeExpression:
	/// UnaryExpression
	/// MultiplicativeExpression * UnaryExpression
	/// MultiplicativeExpression / UnaryExpression
	/// MultiplicativeExpression % UnaryExpression
	/// }<pre>
	fn multiplicative_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.15
	/// <pre>{@code
	/// UnaryExpression:
	/// PreIncrementExpression
	/// PreDecrementExpression
	/// + UnaryExpression
	/// - UnaryExpression
	/// UnaryExpressionNotPlusMinus
	/// PreIncrementExpression:
	/// ++ UnaryExpression
	/// PreDecrementExpression:
	/// -- UnaryExpression
	/// UnaryExpressionNotPlusMinus:
	/// PostfixExpression
	/// ~ UnaryExpression
	/// ! UnaryExpression
	/// CastExpression
	/// SwitchExpression
	/// }<pre>
	fn unary_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.15
	/// <pre>{@code
	/// PreIncrementExpression:
	/// ++ UnaryExpression
	/// }<pre>
	fn pre_increment_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.15
	/// <pre>{@code
	/// PreDecrementExpression:
	/// -- UnaryExpression
	/// }<pre>
	fn pre_decrement_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.15
	/// <pre>{@code
	/// UnaryExpressionNotPlusMinus:
	/// PostfixExpression
	/// ~ UnaryExpression
	/// ! UnaryExpression
	/// CastExpression
	/// SwitchExpression
	/// }<pre>
	fn unary_expression_not_plus_minus(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.15
	/// <pre>{@code
	/// PostfixExpression:
	/// Primary
	/// ExpressionName
	/// PostIncrementExpression
	/// PostDecrementExpression
	/// }<pre>
	fn postfix_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.16
	/// <pre>{@code
	/// CastExpression:
	/// ( PrimitiveType ) UnaryExpression
	/// ( ReferenceType {AdditionalBound} ) UnaryExpressionNotPlusMinus
	/// ( ReferenceType {AdditionalBound} ) LambdaExpression
	/// }<pre>
	/// For Convenience:
	/// <pre>{@code
	/// AdditionalBound:
	/// & InterfaceType
	/// }<pre>
	fn cast_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.8
	/// <pre>{@code
	/// Primary:
	/// PrimaryNoNewArray
	/// ArrayCreationExpression
	/// PrimaryNoNewArray:
	/// Literal
	/// ClassLiteral
	/// this
	/// TypeName . this
	/// ( Expression )
	/// ClassInstanceCreationExpression
	/// FieldAccess
	/// ArrayAccess
	/// MethodInvocation
	/// MethodReference
	/// }<pre>
	fn primary_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// // TODO: Unclear exactly which part of the JLS this relates to - a JavaParser-specific thing with no 1:1 mapping, perhaps?
	fn primary_expression_without_super_suffix(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// // TODO: Unclear exactly which part of the JLS this relates to - a JavaParser-specific thing with no 1:1 mapping, perhaps?
	fn primary_prefix(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// // TODO: Unclear exactly which part of the JLS this relates to - a JavaParser-specific thing with no 1:1 mapping, perhaps?
	fn primary_suffix(&mut self, scope: &crate::com::github::javaparser::ast::expr::expression::Expression) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// // TODO: Unclear exactly which part of the JLS this relates to - a JavaParser-specific thing with no 1:1 mapping, perhaps?
	fn primary_suffix_without_super(&mut self, scope: &crate::com::github::javaparser::ast::expr::expression::Expression) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// Note that a Long Literal is defined as an {@code IntegerLiteral}, suffixed by "L"
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-3.html#jls-3.10.1
	/// <pre>{@code
	/// Literal:
	/// IntegerLiteral
	/// FloatingPointLiteral
	/// BooleanLiteral
	/// CharacterLiteral
	/// StringLiteral
	/// TextBlock
	/// NullLiteral
	/// }</pre>
	fn literal(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-3.html#jls-3.10.3
	/// <pre>{@code
	/// BooleanLiteral:
	/// (one of)
	/// true false
	/// }</pre>
	fn boolean_literal(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-3.html#jls-3.10.8
	/// <pre>{@code
	/// NullLiteral:
	/// null
	/// }</pre>
	fn null_literal(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.12
	/// <pre>{@code
	/// MethodInvocation:
	/// MethodName ( [ArgumentList] )
	/// TypeName . [TypeArguments] Identifier ( [ArgumentList] )
	/// ExpressionName . [TypeArguments] Identifier ( [ArgumentList] )
	/// Primary . [TypeArguments] Identifier ( [ArgumentList] )
	/// super . [TypeArguments] Identifier ( [ArgumentList] )
	/// TypeName . super . [TypeArguments] Identifier ( [ArgumentList] )
	/// ArgumentList:
	/// Expression {, Expression}
	/// }</pre>
	fn arguments(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.12
	/// <pre>{@code
	/// ArgumentList:
	/// Expression {, Expression}
	/// }</pre>
	fn argument_list(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.9
	/// <pre>{@code
	/// ClassInstanceCreationExpression:
	/// UnqualifiedClassInstanceCreationExpression
	/// ExpressionName . UnqualifiedClassInstanceCreationExpression
	/// Primary . UnqualifiedClassInstanceCreationExpression
	/// UnqualifiedClassInstanceCreationExpression:
	/// new [TypeArguments] ClassOrInterfaceTypeToInstantiate ( [ArgumentList] ) [ClassBody]
	/// ClassOrInterfaceTypeToInstantiate:
	/// {Annotation} Identifier {. {Annotation} Identifier} [TypeArgumentsOrDiamond]
	/// TypeArgumentsOrDiamond:
	/// TypeArguments
	/// <>
	/// }</pre>
	/// For Convenience:
	/// <pre>{@code
	/// ArgumentList:
	/// Expression {, Expression}
	/// }</pre>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.10
	/// <pre>{@code
	/// ArrayCreationExpression:
	/// new PrimitiveType DimExprs [Dims]
	/// new ClassOrInterfaceType DimExprs [Dims]
	/// new PrimitiveType Dims ArrayInitializer
	/// new ClassOrInterfaceType Dims ArrayInitializer
	/// DimExprs:
	/// DimExpr {DimExpr}
	/// DimExpr:
	/// {Annotation} [ Expression ]
	/// }</pre>
	/// For Convenience:
	/// <pre>{@code
	/// Dims:
	/// {Annotation} [ ] {{Annotation} [ ]}
	/// }</pre>
	fn allocation_expression(&mut self, scope: &crate::com::github::javaparser::ast::expr::expression::Expression) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.10
	/// <pre>{@code
	/// ArrayCreationExpression:
	/// new PrimitiveType DimExprs [Dims]
	/// new ClassOrInterfaceType DimExprs [Dims]
	/// new PrimitiveType Dims ArrayInitializer
	/// new ClassOrInterfaceType Dims ArrayInitializer
	/// DimExprs:
	/// DimExpr {DimExpr}
	/// DimExpr:
	/// {Annotation} [ Expression ]
	/// }</pre>
	/// For Convenience:
	/// <pre>{@code
	/// Dims:
	/// {Annotation} [ ] {{Annotation} [ ]}
	/// }</pre>
	fn array_creation(&mut self, begin: &crate::com::github::javaparser::java_token::JavaToken, r#type: &crate::com::github::javaparser::ast::r#type::r#type::Type) -> crate::com::github::javaparser::ast::expr::array_creation_expr::ArrayCreationExpr;
	/*
	 * Statement syntax follows.
	 */
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.5
	/// <pre>{@code
	/// Statement:
	/// StatementWithoutTrailingSubstatement
	/// LabeledStatement
	/// IfThenStatement
	/// IfThenElseStatement
	/// WhileStatement
	/// ForStatement
	/// StatementNoShortIf:
	/// StatementWithoutTrailingSubstatement
	/// LabeledStatementNoShortIf
	/// IfThenElseStatementNoShortIf
	/// WhileStatementNoShortIf
	/// ForStatementNoShortIf
	/// StatementWithoutTrailingSubstatement:
	/// Block
	/// EmptyStatement
	/// ExpressionStatement
	/// AssertStatement
	/// SwitchStatement
	/// DoStatement
	/// BreakStatement
	/// ContinueStatement
	/// ReturnStatement
	/// SynchronizedStatement
	/// ThrowStatement
	/// TryStatement
	/// YieldStatement
	/// }</pre>
	fn statement(&mut self) -> crate::com::github::javaparser::ast::stmt::statement::Statement;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.10
	/// <pre>{@code
	/// AssertStatement:
	/// assert Expression ;
	/// assert Expression : Expression ;
	/// }</pre>
	fn assert_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::assert_stmt::AssertStmt;
	/// // TODO: Examine more closely.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.7
	/// <pre>{@code
	/// LabeledStatement:
	/// Identifier : Statement
	/// LabeledStatementNoShortIf:
	/// Identifier : StatementNoShortIf
	/// }</pre>
	fn labeled_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::labeled_stmt::LabeledStmt;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.2
	/// <pre>{@code
	/// Block:
	/// { [BlockStatements] }
	/// BlockStatements:
	/// BlockStatement {BlockStatement}
	/// BlockStatement:
	/// LocalVariableDeclarationStatement
	/// ClassDeclaration
	/// Statement
	/// }</pre>
	fn block(&mut self) -> crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt;
	/// Classes inside body statements can only be abstract or final. The semantic checks must check it.
	/// TODO/FIXME: Note that the JLS specifies {@code ClassDeclaration} (thus {@code NormalClassDeclaration} and {@code EnumDeclaration}, but not interface.
	/// TODO/FIXME: Is this a bug in the grammar?
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-Statement
	/// <pre>{@code
	/// Block:
	/// { [BlockStatements] }
	/// BlockStatements:
	/// BlockStatement {BlockStatement}
	/// BlockStatement:
	/// LocalVariableDeclarationStatement
	/// ClassDeclaration
	/// Statement
	/// }</pre>
	/// For Convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.1
	/// <pre>{@code
	/// ClassDeclaration:
	/// NormalClassDeclaration
	/// EnumDeclaration
	/// NormalClassDeclaration:
	/// {ClassModifier} class TypeIdentifier [TypeParameters] [Superclass] [Superinterfaces] ClassBody
	/// }</pre>
	/// For Convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.9
	/// <pre>{@code
	/// EnumDeclaration:
	/// {ClassModifier} enum TypeIdentifier [Superinterfaces] EnumBody
	/// }</pre>
	fn block_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::statement::Statement;
	fn variable_declaration_expression(&mut self) -> crate::com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.6
	/// <pre>{@code
	/// EmptyStatement:
	/// ;
	/// }</pre>
	fn empty_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::empty_stmt::EmptyStmt;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.27.2
	/// <pre>{@code
	/// LambdaBody:
	/// Expression
	/// Block
	/// }</pre>
	fn lambda_body(&mut self) -> crate::com::github::javaparser::ast::stmt::statement::Statement;
	fn statement_expression(&mut self) -> crate::com::github::javaparser::ast::stmt::expression_stmt::ExpressionStmt;
	/// Note that the {@code SwitchExpression} and {@code SwitchStatemnt} are similar but different. // TODO: Why/How?
	/// // TODO: Examine more closely.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.11
	/// <pre>{@code
	/// SwitchStatement:
	/// switch ( Expression ) SwitchBlock
	/// }</pre>
	/// For Convenience:
	/// <pre>{@code
	/// SwitchBlock:
	/// { SwitchRule {SwitchRule} }
	/// { {SwitchBlockStatementGroup} {SwitchLabel :} }
	/// SwitchRule:
	/// SwitchLabel -> Expression ;
	/// SwitchLabel -> Block
	/// SwitchLabel -> ThrowStatement
	/// SwitchBlockStatementGroup:
	/// SwitchLabel : {SwitchLabel :} BlockStatements
	/// SwitchLabel:
	/// case CaseConstant {, CaseConstant}
	/// default
	/// CaseConstant:
	/// ConditionalExpression
	/// }</pre>
	fn switch_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::switch_stmt::SwitchStmt;
	/// Note that the {@code SwitchExpression} and {@code SwitchStatemnt} are similar but different. // TODO: Why/How?
	/// // TODO: Examine more closely.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.28
	/// <pre>{@code
	/// SwitchExpression:
	/// switch ( Expression ) SwitchBlock
	/// }</pre>
	/// For Convenience:
	/// <pre>{@code
	/// SwitchBlock:
	/// { SwitchRule {SwitchRule} }
	/// { {SwitchBlockStatementGroup} {SwitchLabel :} }
	/// SwitchRule:
	/// SwitchLabel -> Expression ;
	/// SwitchLabel -> Block
	/// SwitchLabel -> ThrowStatement
	/// SwitchBlockStatementGroup:
	/// SwitchLabel : {SwitchLabel :} BlockStatements
	/// SwitchLabel:
	/// case CaseConstant {, CaseConstant}
	/// default
	/// CaseConstant:
	/// ConditionalExpression
	/// }</pre>
	fn switch_expression(&mut self) -> crate::com::github::javaparser::ast::expr::switch_expr::SwitchExpr;
	/// Note that the {@code SwitchBlock} (JLS) and {@code SwitchEntry} (JavaParser) are equivlent.
	/// // TODO: Examine more closely.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.11.1
	/// <pre>{@code
	/// SwitchBlock:
	/// { SwitchRule {SwitchRule} }
	/// { {SwitchBlockStatementGroup} {SwitchLabel :} }
	/// SwitchRule:
	/// SwitchLabel -> Expression ;
	/// SwitchLabel -> Block
	/// SwitchLabel -> ThrowStatement
	/// SwitchBlockStatementGroup:
	/// SwitchLabel : {SwitchLabel :} BlockStatements
	/// SwitchLabel:
	/// case CaseConstant {, CaseConstant}
	/// case null [, default]
	/// case CasePattern [Guard]
	/// default
	/// CaseConstant:
	/// ConditionalExpression
	/// CasePattern:
	/// Pattern
	/// Guard:
	/// when Expression
	/// }</pre>
	fn switch_entry(&mut self) -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry;
	/// This method provides special handling for the case
	/// <pre>{@code
	/// SwitchRule:
	/// SwitchLabel -> Expression ;
	/// }</pre}
	/// for switch entries in the JLS. The expression in the entry body is
	/// represented as an ExpressionStmt in JavaParser, but the regular
	/// StatementExpression() production cannot be used since that only
	/// supports a subset of expressions while any expression is supported
	/// in the entry body.
	fn switch_entry_expression(&mut self) -> crate::com::github::javaparser::ast::stmt::expression_stmt::ExpressionStmt;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.9
	/// <pre>{@code
	/// IfThenStatement:
	/// if ( Expression ) Statement
	/// IfThenElseStatement:
	/// if ( Expression ) StatementNoShortIf else Statement
	/// IfThenElseStatementNoShortIf:
	/// if ( Expression ) StatementNoShortIf else StatementNoShortIf
	/// }</pre>
	fn if_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::if_stmt::IfStmt;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.12
	/// <pre>{@code
	/// WhileStatement:
	/// while ( Expression ) Statement
	/// WhileStatementNoShortIf:
	/// while ( Expression ) StatementNoShortIf
	/// }</pre>
	fn while_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::while_stmt::WhileStmt;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.12
	/// <pre>{@code
	/// DoStatement:
	/// do Statement while ( Expression ) ;
	/// }</pre>
	fn do_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::do_stmt::DoStmt;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.14
	/// <pre>{@code
	/// ForStatement:
	/// BasicForStatement
	/// EnhancedForStatement
	/// ForStatementNoShortIf:
	/// BasicForStatementNoShortIf
	/// EnhancedForStatementNoShortIf
	/// }</pre>
	fn for_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::statement::Statement;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.14
	/// <pre>{@code
	/// BasicForStatement:
	/// for ( [ForInit] ; [Expression] ; [ForUpdate] ) Statement
	/// BasicForStatementNoShortIf:
	/// for ( [ForInit] ; [Expression] ; [ForUpdate] ) StatementNoShortIf
	/// ForInit:
	/// StatementExpressionList
	/// LocalVariableDeclaration
	/// ForUpdate:
	/// StatementExpressionList
	/// StatementExpressionList:
	/// StatementExpression {, StatementExpression}
	/// }</pre>
	fn for_init(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.14
	/// <pre>{@code
	/// BasicForStatement:
	/// for ( [ForInit] ; [Expression] ; [ForUpdate] ) Statement
	/// BasicForStatementNoShortIf:
	/// for ( [ForInit] ; [Expression] ; [ForUpdate] ) StatementNoShortIf
	/// ForInit:
	/// StatementExpressionList
	/// LocalVariableDeclaration
	/// ForUpdate:
	/// StatementExpressionList
	/// StatementExpressionList:
	/// StatementExpression {, StatementExpression}
	/// }</pre>
	fn expression_list(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.14
	/// <pre>{@code
	/// BasicForStatement:
	/// for ( [ForInit] ; [Expression] ; [ForUpdate] ) Statement
	/// BasicForStatementNoShortIf:
	/// for ( [ForInit] ; [Expression] ; [ForUpdate] ) StatementNoShortIf
	/// ForInit:
	/// StatementExpressionList
	/// LocalVariableDeclaration
	/// ForUpdate:
	/// StatementExpressionList
	/// StatementExpressionList:
	/// StatementExpression {, StatementExpression}
	/// }</pre>
	fn for_update(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.15
	/// <pre>{@code
	/// BreakStatement:
	/// break [Identifier] ;
	/// }</pre>
	fn break_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::break_stmt::BreakStmt;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.21
	/// <pre>{@code
	/// YieldStatement:
	/// yield Expression ;
	/// }</pre>
	fn yield_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::yield_stmt::YieldStmt;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.16
	/// <pre>{@code
	/// ContinueStatement:
	/// continue [Identifier] ;
	/// }</pre>
	fn continue_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::continue_stmt::ContinueStmt;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.17
	/// <pre>{@code
	/// ReturnStatement:
	/// return [Expression] ;
	/// }</pre>
	fn return_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::return_stmt::ReturnStmt;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.18
	/// <pre>{@code
	/// ThrowStatement:
	/// throw Expression ;
	/// }</pre>
	fn throw_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::throw_stmt::ThrowStmt;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.19
	/// <pre>{@code
	/// SynchronizedStatement:
	/// synchronized ( Expression ) Block
	/// }</pre>
	fn synchronized_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::synchronized_stmt::SynchronizedStmt;
	/// // TODO: Examine more closely.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.20
	/// <pre>{@code
	/// TryStatement:
	/// try Block Catches
	/// try Block [Catches] Finally
	/// TryWithResourcesStatement
	/// Catches:
	/// CatchClause {CatchClause}
	/// CatchClause:
	/// catch ( CatchFormalParameter ) Block
	/// CatchFormalParameter:
	/// {VariableModifier} CatchType VariableDeclaratorId
	/// CatchType:
	/// UnannClassType {| ClassType}
	/// Finally:
	/// finally Block
	/// }<pre>
	/// For Convenience:
	/// <pre>{@code
	/// VariableModifier:
	/// Annotation
	/// final
	/// VariableDeclaratorId:
	/// Identifier [Dims]
	/// Dims:
	/// {Annotation} [ ] {{Annotation} [ ]}
	/// }<pre>
	fn try_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::try_stmt::TryStmt;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.20.3
	/// <pre>{@code
	/// TryWithResourcesStatement:
	/// try ResourceSpecification Block [Catches] [Finally]
	/// ResourceSpecification:
	/// ( ResourceList [;] )
	/// ResourceList:
	/// Resource {; Resource}
	/// Resource:
	/// {VariableModifier} LocalVariableType Identifier = Expression
	/// VariableAccess
	/// VariableAccess:
	/// ExpressionName
	/// FieldAccess
	/// }<pre>
	/// For Convenience:
	/// <pre>{@code
	/// VariableModifier:
	/// Annotation
	/// final
	/// LocalVariableType:
	/// UnannType
	/// var
	/// }<pre>
	fn resource_specification(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.20.3
	/// <pre>{@code
	/// ResourceList:
	/// Resource {; Resource}
	/// Resource:
	/// {VariableModifier} LocalVariableType Identifier = Expression
	/// VariableAccess
	/// VariableAccess:
	/// ExpressionName
	/// FieldAccess
	/// }<pre>
	/// For Convenience:
	/// <pre>{@code
	/// VariableModifier:
	/// Annotation
	/// final
	/// LocalVariableType:
	/// UnannType
	/// var
	/// }<pre>
	fn resources(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// // TODO: Examine more closely.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.20.3
	/// <pre>{@code
	/// Resource:
	/// {VariableModifier} LocalVariableType Identifier = Expression
	/// VariableAccess
	/// VariableAccess:
	/// ExpressionName
	/// FieldAccess
	/// }<pre>
	/// For Convenience:
	/// <pre>{@code
	/// VariableModifier:
	/// Annotation
	/// final
	/// LocalVariableType:
	/// UnannType
	/// var
	/// }<pre>
	fn resource(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/* We use productions to match >>>, >> and > so that we can keep the
	 * type declaration syntax with generics clean
	 */
	fn r_u_n_s_i_g_n_e_d_s_h_i_f_t(&mut self) /* thrown(com.github.javaparser.ParseException) */;
	fn r_s_i_g_n_e_d_s_h_i_f_t(&mut self) /* thrown(com.github.javaparser.ParseException) */;
	/*  ANNOTATION SYNTAX - Annotation syntax follows. */
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.7
	/// <pre>{@code
	/// Annotation:
	/// NormalAnnotation
	/// MarkerAnnotation
	/// SingleElementAnnotation
	/// }<pre>
	fn annotations(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.7
	/// <pre>{@code
	/// Annotation:
	/// NormalAnnotation
	/// MarkerAnnotation
	/// SingleElementAnnotation
	/// }<pre>
	/// For Convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.7.1
	/// <pre>{@code
	/// NormalAnnotation:
	/// @ TypeName ( [ElementValuePairList] )
	/// ElementValuePairList:
	/// ElementValuePair {, ElementValuePair}
	/// ElementValuePair:
	/// Identifier = ElementValue
	/// ElementValue:
	/// ConditionalExpression
	/// ElementValueArrayInitializer
	/// Annotation
	/// ElementValueArrayInitializer:
	/// { [ElementValueList] [,] }
	/// ElementValueList:
	/// ElementValue {, ElementValue}
	/// }<pre>
	/// For Convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.7.2
	/// <blockquote>
	/// It [The marker annotation] is shorthand for the normal annotation:
	/// {@code @TypeName()}
	/// </blockquote>
	/// <pre>{@code
	/// MarkerAnnotation:
	/// @ TypeName
	/// }<pre>
	/// For Convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.7.3
	/// <blockquote>
	/// It [The single element annotation] is shorthand for the normal annotation:
	/// {@code @TypeName(value = ElementValue)}
	/// </blockquote>
	/// <pre>{@code
	/// SingleElementAnnotation:
	/// @ TypeName ( ElementValue )
	/// }<pre>
	fn annotation(&mut self) -> crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr;
	/// Note that {@code MemberValuePairs} (JavaParser) is synonymous with {@code ElementValuePairList} (JLS)
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.7.1
	/// <pre>{@code
	/// NormalAnnotation:
	/// @ TypeName ( [ElementValuePairList] )
	/// ElementValuePairList:
	/// ElementValuePair {, ElementValuePair}
	/// ElementValuePair:
	/// Identifier = ElementValue
	/// }<pre>
	fn member_value_pairs(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// Note that {@code MemberValuePair} (JavaParser) is synonymous with {@code ElementValuePair} (JLS)
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.7.1
	/// <pre>{@code
	/// ElementValuePair:
	/// Identifier = ElementValue
	/// ElementValue:
	/// ConditionalExpression
	/// ElementValueArrayInitializer
	/// Annotation
	/// ElementValueArrayInitializer:
	/// { [ElementValueList] [,] }
	/// ElementValueList:
	/// ElementValue {, ElementValue}
	/// }<pre>
	fn member_value_pair(&mut self) -> crate::com::github::javaparser::ast::expr::member_value_pair::MemberValuePair;
	/// Note that {@code MemberValue} (JavaParser) is synonymous with {@code ElementValue} (JLS)
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.7.1
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-ElementValue
	/// <pre>{@code
	/// ElementValue:
	/// ConditionalExpression
	/// ElementValueArrayInitializer
	/// Annotation
	/// ElementValueArrayInitializer:
	/// { [ElementValueList] [,] }
	/// ElementValueList:
	/// ElementValue {, ElementValue}
	/// }<pre>
	fn member_value(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/// Note that {@code MemberValueArrayInitializer} (JavaParser) is synonymous with {@code ElementValueArrayInitializer} (JLS)
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.7.1
	/// <pre>{@code
	/// ElementValueArrayInitializer:
	/// { [ElementValueList] [,] }
	/// ElementValueList:
	/// ElementValue {, ElementValue}
	/// }<pre>
	fn member_value_array_initializer(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/* ANNOTATION TYPES */
	/// <blockquote>
	/// An annotation type declaration specifies a new annotation type, a special kind of interface type.
	/// To distinguish an annotation type declaration from a normal interface declaration, the keyword interface is preceded by an at-sign (@).
	/// </blockquote>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.6
	/// <pre>{@code
	/// AnnotationTypeDeclaration:
	/// {InterfaceModifier} @ interface TypeIdentifier AnnotationTypeBody
	/// }<pre>
	fn annotation_type_declaration(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.6.1
	/// <pre>{@code
	/// AnnotationTypeBody:
	/// { {AnnotationTypeMemberDeclaration} }
	/// AnnotationTypeMemberDeclaration:
	/// AnnotationTypeElementDeclaration
	/// ConstantDeclaration
	/// ClassDeclaration
	/// InterfaceDeclaration
	/// ;
	/// }<pre>
	fn annotation_type_body(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList;
	/// Note that {@code AnnotationTypeMemberDeclaration} (JLS) and {@code AnnotationBodyDeclaration} (JavaParser) are synonymous.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.6.1
	/// <pre>{@code
	/// AnnotationTypeBody:
	/// { {AnnotationTypeMemberDeclaration} }
	/// AnnotationTypeMemberDeclaration:
	/// AnnotationTypeElementDeclaration
	/// ConstantDeclaration
	/// ClassDeclaration
	/// InterfaceDeclaration
	/// ;
	/// AnnotationTypeElementDeclaration:
	/// {AnnotationTypeElementModifier} UnannType Identifier ( ) [Dims] [DefaultValue] ;
	/// AnnotationTypeElementModifier:
	/// (one of)
	/// Annotation public
	/// abstract
	/// ClassDeclaration:
	/// NormalClassDeclaration
	/// EnumDeclaration
	/// RecordDeclaration
	/// }<pre>
	/// For Convenience:
	/// <pre>{@code
	/// Dims:
	/// {Annotation} [ ] {{Annotation} [ ]}
	/// }<pre>
	fn annotation_body_declaration(&mut self) -> crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration;
	/// Note that {@code AnnotationTypeElementDeclaration} (JLS) and {@code AnnotationTypeMemberDeclaration} (JavaParser) are synonymous.
	/// // TODO/FIXME: Consider missing `[Dims] (present in the JLS, but not the JavaParser grammar)
	/// // TODO/FIXME: {AnnotationTypeElementModifier} UnannType Identifier ( ) [Dims] [DefaultValue] ;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.6.1
	/// <pre>{@code
	/// AnnotationTypeElementDeclaration:
	/// {AnnotationTypeElementModifier} UnannType Identifier ( ) [Dims] [DefaultValue] ;
	/// AnnotationTypeElementModifier:
	/// (one of)
	/// Annotation public
	/// abstract
	/// }<pre>
	/// For Convenience:
	/// <pre>{@code
	/// Dims:
	/// {Annotation} [ ] {{Annotation} [ ]}
	/// }<pre>
	fn annotation_type_member_declaration(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::body::annotation_member_declaration::AnnotationMemberDeclaration;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.6.2
	/// <pre>{@code
	/// DefaultValue:
	/// default ElementValue
	/// }<pre>
	/// For Convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.7.1
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-ElementValue
	/// <pre>{@code
	/// ElementValue:
	/// ConditionalExpression
	/// ElementValueArrayInitializer
	/// Annotation
	/// ElementValueArrayInitializer:
	/// { [ElementValueList] [,] }
	/// ElementValueList:
	/// ElementValue {, ElementValue}
	/// }<pre>
	fn default_value(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	/* MODULES - Module syntax follows */
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-7.html#jls-ModuleDirective
	/// <pre>{@code
	/// ModuleDirective:
	/// requires {RequiresModifier} ModuleName ;
	/// exports PackageName [to ModuleName {, ModuleName}] ;
	/// opens PackageName [to ModuleName {, ModuleName}] ;
	/// uses TypeName ;
	/// provides TypeName with TypeName {, TypeName} ;
	/// RequiresModifier:
	/// (one of)
	/// transitive static
	/// }<pre>
	fn module_directive(&mut self) -> crate::com::github::javaparser::ast::modules::module_directive::ModuleDirective;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-7.html#jls-7.7
	/// <pre>{@code
	/// ModuleDeclaration:
	/// {Annotation} [open] module Identifier {. Identifier} { {ModuleDirective} }
	/// }<pre>
	fn module_declaration(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration;
	/* Rules for matching partial inputs.
	 * These rules are needed to properly terminate them -
	 * if we simply use the usual rules, they will ignore everything in the provider
	 * after they matched their desired input, which will lead to unexpected behaviour
	 */
	fn block_parse_start(&mut self) -> crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt;
	fn block_statement_parse_start(&mut self) -> crate::com::github::javaparser::ast::stmt::statement::Statement;
	fn import_declaration_parse_start(&mut self) -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration;
	fn expression_parse_start(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression;
	fn annotation_parse_start(&mut self) -> crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr;
	fn annotation_body_declaration_parse_start(&mut self) -> crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration;
	fn class_or_interface_body_declaration_parse_start(&mut self) -> crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration;
	fn class_or_interface_type_parse_start(&mut self) -> crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType;
	fn result_type_parse_start(&mut self) -> crate::com::github::javaparser::ast::r#type::r#type::Type;
	fn variable_declaration_expression_parse_start(&mut self) -> crate::com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr;
	fn explicit_constructor_invocation_parse_start(&mut self) -> crate::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt;
	fn name_parse_start(&mut self) -> crate::com::github::javaparser::ast::expr::name::Name;
	fn simple_name_parse_start(&mut self) -> crate::com::github::javaparser::ast::expr::simple_name::SimpleName;
	fn parameter_parse_start(&mut self) -> crate::com::github::javaparser::ast::body::parameter::Parameter;
	fn package_declaration_parse_start(&mut self) -> crate::com::github::javaparser::ast::package_declaration::PackageDeclaration;
	fn type_declaration_parse_start(&mut self) -> crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration;
	fn module_declaration_parse_start(&mut self) -> crate::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration;
	fn module_directive_parse_start(&mut self) -> crate::com::github::javaparser::ast::modules::module_directive::ModuleDirective;
	fn type_parameter_parse_start(&mut self) -> crate::com::github::javaparser::ast::r#type::type_parameter::TypeParameter;
	fn method_declaration_parse_start(&mut self) -> crate::com::github::javaparser::ast::body::method_declaration::MethodDeclaration;
	fn jj_2_1(&mut self, xla: i32) -> bool;
	fn jj_2_2(&mut self, xla: i32) -> bool;
	fn jj_2_3(&mut self, xla: i32) -> bool;
	fn jj_2_4(&mut self, xla: i32) -> bool;
	fn jj_2_5(&mut self, xla: i32) -> bool;
	fn jj_2_6(&mut self, xla: i32) -> bool;
	fn jj_2_7(&mut self, xla: i32) -> bool;
	fn jj_2_8(&mut self, xla: i32) -> bool;
	fn jj_2_9(&mut self, xla: i32) -> bool;
	fn jj_2_10(&mut self, xla: i32) -> bool;
	fn jj_2_11(&mut self, xla: i32) -> bool;
	fn jj_2_12(&mut self, xla: i32) -> bool;
	fn jj_2_13(&mut self, xla: i32) -> bool;
	fn jj_2_14(&mut self, xla: i32) -> bool;
	fn jj_2_15(&mut self, xla: i32) -> bool;
	fn jj_2_16(&mut self, xla: i32) -> bool;
	fn jj_2_17(&mut self, xla: i32) -> bool;
	fn jj_2_18(&mut self, xla: i32) -> bool;
	fn jj_2_19(&mut self, xla: i32) -> bool;
	fn jj_2_20(&mut self, xla: i32) -> bool;
	fn jj_2_21(&mut self, xla: i32) -> bool;
	fn jj_2_22(&mut self, xla: i32) -> bool;
	fn jj_2_23(&mut self, xla: i32) -> bool;
	fn jj_2_24(&mut self, xla: i32) -> bool;
	fn jj_2_25(&mut self, xla: i32) -> bool;
	fn jj_2_26(&mut self, xla: i32) -> bool;
	fn jj_2_27(&mut self, xla: i32) -> bool;
	fn jj_2_28(&mut self, xla: i32) -> bool;
	fn jj_2_29(&mut self, xla: i32) -> bool;
	fn jj_2_30(&mut self, xla: i32) -> bool;
	fn jj_2_31(&mut self, xla: i32) -> bool;
	fn jj_2_32(&mut self, xla: i32) -> bool;
	fn jj_2_33(&mut self, xla: i32) -> bool;
	fn jj_2_34(&mut self, xla: i32) -> bool;
	fn jj_2_35(&mut self, xla: i32) -> bool;
	fn jj_2_36(&mut self, xla: i32) -> bool;
	fn jj_2_37(&mut self, xla: i32) -> bool;
	fn jj_2_38(&mut self, xla: i32) -> bool;
	fn jj_2_39(&mut self, xla: i32) -> bool;
	fn jj_2_40(&mut self, xla: i32) -> bool;
	fn jj_2_41(&mut self, xla: i32) -> bool;
	fn jj_2_42(&mut self, xla: i32) -> bool;
	fn jj_2_43(&mut self, xla: i32) -> bool;
	fn jj_2_44(&mut self, xla: i32) -> bool;
	fn jj_2_45(&mut self, xla: i32) -> bool;
	fn jj_2_46(&mut self, xla: i32) -> bool;
	fn jj_2_47(&mut self, xla: i32) -> bool;
	fn jj_2_48(&mut self, xla: i32) -> bool;
	fn jj_2_49(&mut self, xla: i32) -> bool;
	fn jj_2_50(&mut self, xla: i32) -> bool;
	fn jj_2_51(&mut self, xla: i32) -> bool;
	fn jj_2_52(&mut self, xla: i32) -> bool;
	fn jj_2_53(&mut self, xla: i32) -> bool;
	fn jj_2_54(&mut self, xla: i32) -> bool;
	fn jj_2_55(&mut self, xla: i32) -> bool;
	fn jj_2_56(&mut self, xla: i32) -> bool;
	fn jj_2_57(&mut self, xla: i32) -> bool;
	fn jj_2_58(&mut self, xla: i32) -> bool;
	fn jj_2_59(&mut self, xla: i32) -> bool;
	fn jj_2_60(&mut self, xla: i32) -> bool;
	fn jj_2_61(&mut self, xla: i32) -> bool;
	fn jj_2_62(&mut self, xla: i32) -> bool;
	fn jj_2_63(&mut self, xla: i32) -> bool;
	fn jj_2_64(&mut self, xla: i32) -> bool;
	fn jj_2_65(&mut self, xla: i32) -> bool;
	fn jj_2_66(&mut self, xla: i32) -> bool;
	fn jj_2_67(&mut self, xla: i32) -> bool;
	fn jj_2_68(&mut self, xla: i32) -> bool;
	fn jj_2_69(&mut self, xla: i32) -> bool;
	fn jj_2_70(&mut self, xla: i32) -> bool;
	fn jj_2_71(&mut self, xla: i32) -> bool;
	fn jj_2_72(&mut self, xla: i32) -> bool;
	fn jj_2_73(&mut self, xla: i32) -> bool;
	fn jj_2_74(&mut self, xla: i32) -> bool;
	fn jj_2_75(&mut self, xla: i32) -> bool;
	fn jj_2_76(&mut self, xla: i32) -> bool;
	fn jj_2_77(&mut self, xla: i32) -> bool;
	fn jj_2_78(&mut self, xla: i32) -> bool;
	fn jj_2_79(&mut self, xla: i32) -> bool;
	fn jj_2_80(&mut self, xla: i32) -> bool;
	fn jj_3_r_459(&mut self) -> bool;
	fn jj_3_r_117(&mut self) -> bool;
	fn jj_3_49(&mut self) -> bool;
	fn jj_3_r_300(&mut self) -> bool;
	fn jj_3_67(&mut self) -> bool;
	fn jj_3_r_192(&mut self) -> bool;
	fn jj_3_19(&mut self) -> bool;
	fn jj_3_r_356(&mut self) -> bool;
	fn jj_3_r_86(&mut self) -> bool;
	fn jj_3_r_383(&mut self) -> bool;
	fn jj_3_r_471(&mut self) -> bool;
	fn jj_3_r_118(&mut self) -> bool;
	fn jj_3_r_384(&mut self) -> bool;
	fn jj_3_r_385(&mut self) -> bool;
	fn jj_3_r_193(&mut self) -> bool;
	fn jj_3_r_518(&mut self) -> bool;
	fn jj_3_r_386(&mut self) -> bool;
	fn jj_3_r_387(&mut self) -> bool;
	fn jj_3_14(&mut self) -> bool;
	fn jj_3_r_238(&mut self) -> bool;
	fn jj_3_r_388(&mut self) -> bool;
	fn jj_3_15(&mut self) -> bool;
	fn jj_3_r_239(&mut self) -> bool;
	fn jj_3_r_240(&mut self) -> bool;
	fn jj_3_r_389(&mut self) -> bool;
	fn jj_3_16(&mut self) -> bool;
	fn jj_3_r_298(&mut self) -> bool;
	fn jj_3_17(&mut self) -> bool;
	fn jj_3_r_299(&mut self) -> bool;
	fn jj_3_r_94(&mut self) -> bool;
	fn jj_3_18(&mut self) -> bool;
	fn jj_3_r_194(&mut self) -> bool;
	fn jj_3_50(&mut self) -> bool;
	fn jj_3_r_123(&mut self) -> bool;
	fn jj_3_r_516(&mut self) -> bool;
	fn jj_3_r_106(&mut self) -> bool;
	fn jj_3_r_92(&mut self) -> bool;
	fn jj_3_r_242(&mut self) -> bool;
	fn jj_3_r_66(&mut self) -> bool;
	fn jj_3_33(&mut self) -> bool;
	fn jj_3_r_141(&mut self) -> bool;
	fn jj_3_r_95(&mut self) -> bool;
	fn jj_3_r_302(&mut self) -> bool;
	fn jj_3_r_343(&mut self) -> bool;
	fn jj_3_r_261(&mut self) -> bool;
	fn jj_3_r_375(&mut self) -> bool;
	fn jj_3_r_303(&mut self) -> bool;
	fn jj_3_r_319(&mut self) -> bool;
	fn jj_3_r_359(&mut self) -> bool;
	fn jj_3_r_320(&mut self) -> bool;
	fn jj_3_r_360(&mut self) -> bool;
	fn jj_3_r_321(&mut self) -> bool;
	fn jj_3_r_322(&mut self) -> bool;
	fn jj_3_r_323(&mut self) -> bool;
	fn jj_3_r_324(&mut self) -> bool;
	fn jj_3_r_325(&mut self) -> bool;
	fn jj_3_r_128(&mut self) -> bool;
	fn jj_3_r_326(&mut self) -> bool;
	fn jj_3_r_136(&mut self) -> bool;
	fn jj_3_r_207(&mut self) -> bool;
	fn jj_3_r_105(&mut self) -> bool;
	fn jj_3_r_166(&mut self) -> bool;
	fn jj_3_r_167(&mut self) -> bool;
	fn jj_3_r_367(&mut self) -> bool;
	fn jj_3_r_168(&mut self) -> bool;
	fn jj_3_r_169(&mut self) -> bool;
	fn jj_3_r_170(&mut self) -> bool;
	fn jj_3_r_171(&mut self) -> bool;
	fn jj_3_r_344(&mut self) -> bool;
	fn jj_3_r_172(&mut self) -> bool;
	fn jj_3_r_400(&mut self) -> bool;
	fn jj_3_r_173(&mut self) -> bool;
	fn jj_3_r_174(&mut self) -> bool;
	fn jj_3_r_376(&mut self) -> bool;
	fn jj_3_r_401(&mut self) -> bool;
	fn jj_3_r_175(&mut self) -> bool;
	fn jj_3_r_176(&mut self) -> bool;
	fn jj_3_r_177(&mut self) -> bool;
	fn jj_3_r_134(&mut self) -> bool;
	fn jj_3_r_345(&mut self) -> bool;
	fn jj_3_r_377(&mut self) -> bool;
	fn jj_3_r_120(&mut self) -> bool;
	fn jj_3_r_178(&mut self) -> bool;
	fn jj_3_r_196(&mut self) -> bool;
	fn jj_3_r_301(&mut self) -> bool;
	fn jj_3_r_244(&mut self) -> bool;
	fn jj_3_r_346(&mut self) -> bool;
	fn jj_3_r_304(&mut self) -> bool;
	fn jj_3_r_96(&mut self) -> bool;
	fn jj_3_r_151(&mut self) -> bool;
	fn jj_3_r_152(&mut self) -> bool;
	fn jj_3_r_234(&mut self) -> bool;
	fn jj_3_r_361(&mut self) -> bool;
	fn jj_3_r_347(&mut self) -> bool;
	fn jj_3_r_357(&mut self) -> bool;
	fn jj_3_r_393(&mut self) -> bool;
	fn jj_3_1(&mut self) -> bool;
	fn jj_3_r_221(&mut self) -> bool;
	fn jj_3_r_394(&mut self) -> bool;
	fn jj_3_20(&mut self) -> bool;
	fn jj_3_2(&mut self) -> bool;
	fn jj_3_r_291(&mut self) -> bool;
	fn jj_3_r_390(&mut self) -> bool;
	fn jj_3_r_268(&mut self) -> bool;
	fn jj_3_r_348(&mut self) -> bool;
	fn jj_3_r_378(&mut self) -> bool;
	fn jj_3_r_333(&mut self) -> bool;
	fn jj_3_r_505(&mut self) -> bool;
	fn jj_3_r_413(&mut self) -> bool;
	fn jj_3_r_334(&mut self) -> bool;
	fn jj_3_r_436(&mut self) -> bool;
	fn jj_3_r_335(&mut self) -> bool;
	fn jj_3_r_513(&mut self) -> bool;
	fn jj_3_r_350(&mut self) -> bool;
	fn jj_3_r_455(&mut self) -> bool;
	fn jj_3_r_456(&mut self) -> bool;
	fn jj_3_r_371(&mut self) -> bool;
	fn jj_3_r_414(&mut self) -> bool;
	fn jj_3_r_470(&mut self) -> bool;
	fn jj_3_r_517(&mut self) -> bool;
	fn jj_3_r_372(&mut self) -> bool;
	fn jj_3_r_457(&mut self) -> bool;
	fn jj_3_3(&mut self) -> bool;
	fn jj_3_51(&mut self) -> bool;
	fn jj_3_r_65(&mut self) -> bool;
	fn jj_3_r_140(&mut self) -> bool;
	fn jj_3_r_506(&mut self) -> bool;
	fn jj_3_r_514(&mut self) -> bool;
	fn jj_3_r_293(&mut self) -> bool;
	fn jj_3_r_379(&mut self) -> bool;
	fn jj_3_r_122(&mut self) -> bool;
	fn jj_3_r_437(&mut self) -> bool;
	fn jj_3_r_370(&mut self) -> bool;
	fn jj_3_52(&mut self) -> bool;
	fn jj_3_r_402(&mut self) -> bool;
	fn jj_3_r_125(&mut self) -> bool;
	fn jj_3_r_405(&mut self) -> bool;
	fn jj_3_68(&mut self) -> bool;
	fn jj_3_4(&mut self) -> bool;
	fn jj_3_r_406(&mut self) -> bool;
	fn jj_3_r_93(&mut self) -> bool;
	fn jj_3_r_447(&mut self) -> bool;
	fn jj_3_r_150(&mut self) -> bool;
	fn jj_3_r_218(&mut self) -> bool;
	fn jj_3_r_219(&mut self) -> bool;
	fn jj_3_r_220(&mut self) -> bool;
	fn jj_3_r_440(&mut self) -> bool;
	fn jj_3_21(&mut self) -> bool;
	fn jj_3_69(&mut self) -> bool;
	fn jj_3_r_232(&mut self) -> bool;
	fn jj_3_r_430(&mut self) -> bool;
	fn jj_3_53(&mut self) -> bool;
	fn jj_3_54(&mut self) -> bool;
	fn jj_3_r_129(&mut self) -> bool;
	fn jj_3_r_465(&mut self) -> bool;
	fn jj_3_55(&mut self) -> bool;
	fn jj_3_r_275(&mut self) -> bool;
	fn jj_3_r_276(&mut self) -> bool;
	fn jj_3_r_277(&mut self) -> bool;
	fn jj_3_5(&mut self) -> bool;
	fn jj_3_r_278(&mut self) -> bool;
	fn jj_3_r_474(&mut self) -> bool;
	fn jj_3_r_279(&mut self) -> bool;
	fn jj_3_r_280(&mut self) -> bool;
	fn jj_3_r_475(&mut self) -> bool;
	fn jj_3_r_281(&mut self) -> bool;
	fn jj_3_r_282(&mut self) -> bool;
	fn jj_3_r_283(&mut self) -> bool;
	fn jj_3_r_68(&mut self) -> bool;
	fn jj_3_r_284(&mut self) -> bool;
	fn jj_3_r_285(&mut self) -> bool;
	fn jj_3_r_331(&mut self) -> bool;
	fn jj_3_r_69(&mut self) -> bool;
	fn jj_3_r_286(&mut self) -> bool;
	fn jj_3_r_135(&mut self) -> bool;
	fn jj_3_r_287(&mut self) -> bool;
	fn jj_3_r_70(&mut self) -> bool;
	fn jj_3_r_288(&mut self) -> bool;
	fn jj_3_r_368(&mut self) -> bool;
	fn jj_3_r_71(&mut self) -> bool;
	fn jj_3_r_109(&mut self) -> bool;
	fn jj_3_r_72(&mut self) -> bool;
	fn jj_3_r_205(&mut self) -> bool;
	fn jj_3_r_179(&mut self) -> bool;
	fn jj_3_r_73(&mut self) -> bool;
	fn jj_3_r_74(&mut self) -> bool;
	fn jj_3_70(&mut self) -> bool;
	fn jj_3_r_75(&mut self) -> bool;
	fn jj_3_r_180(&mut self) -> bool;
	fn jj_3_r_76(&mut self) -> bool;
	fn jj_3_r_206(&mut self) -> bool;
	fn jj_3_r_77(&mut self) -> bool;
	fn jj_3_r_127(&mut self) -> bool;
	fn jj_3_34(&mut self) -> bool;
	fn jj_3_r_78(&mut self) -> bool;
	fn jj_3_r_79(&mut self) -> bool;
	fn jj_3_r_200(&mut self) -> bool;
	fn jj_3_r_80(&mut self) -> bool;
	fn jj_3_r_112(&mut self) -> bool;
	fn jj_3_r_81(&mut self) -> bool;
	fn jj_3_r_82(&mut self) -> bool;
	fn jj_3_r_380(&mut self) -> bool;
	fn jj_3_r_83(&mut self) -> bool;
	fn jj_3_r_111(&mut self) -> bool;
	fn jj_3_r_182(&self) -> bool;
	fn jj_3_r_407(&mut self) -> bool;
	fn jj_3_r_408(&mut self) -> bool;
	fn jj_3_r_126(&mut self) -> bool;
	fn jj_3_r_181(&self) -> bool;
	fn jj_3_r_332(&mut self) -> bool;
	fn jj_3_35(&mut self) -> bool;
	fn jj_3_r_369(&mut self) -> bool;
	fn jj_3_r_103(&mut self) -> bool;
	fn jj_3_r_107(&mut self) -> bool;
	fn jj_3_r_164(&mut self) -> bool;
	fn jj_3_r_149(&mut self) -> bool;
	fn jj_3_71(&mut self) -> bool;
	fn jj_3_r_119(&mut self) -> bool;
	fn jj_3_r_231(&mut self) -> bool;
	fn jj_3_r_235(&mut self) -> bool;
	fn jj_3_r_195(&mut self) -> bool;
	fn jj_3_r_273(&mut self) -> bool;
	fn jj_3_r_274(&mut self) -> bool;
	fn jj_3_r_311(&mut self) -> bool;
	fn jj_3_r_312(&mut self) -> bool;
	fn jj_3_r_313(&mut self) -> bool;
	fn jj_3_r_314(&mut self) -> bool;
	fn jj_3_r_108(&mut self) -> bool;
	fn jj_3_r_97(&mut self) -> bool;
	fn jj_3_r_292(&mut self) -> bool;
	fn jj_3_r_142(&mut self) -> bool;
	fn jj_3_r_100(&mut self) -> bool;
	fn jj_3_r_351(&mut self) -> bool;
	fn jj_3_r_153(&mut self) -> bool;
	fn jj_3_r_255(&mut self) -> bool;
	fn jj_3_r_222(&mut self) -> bool;
	fn jj_3_r_381(&mut self) -> bool;
	fn jj_3_r_156(&mut self) -> bool;
	fn jj_3_r_315(&mut self) -> bool;
	fn jj_3_r_256(&mut self) -> bool;
	fn jj_3_r_157(&mut self) -> bool;
	fn jj_3_72(&mut self) -> bool;
	fn jj_3_22(&mut self) -> bool;
	fn jj_3_r_139(&mut self) -> bool;
	fn jj_3_r_257(&self) -> bool;
	fn jj_3_56(&mut self) -> bool;
	fn jj_3_r_158(&mut self) -> bool;
	fn jj_3_r_137(&mut self) -> bool;
	fn jj_3_r_211(&mut self) -> bool;
	fn jj_3_73(&mut self) -> bool;
	fn jj_3_r_212(&mut self) -> bool;
	fn jj_3_r_159(&mut self) -> bool;
	fn jj_3_57(&mut self) -> bool;
	fn jj_3_r_160(&mut self) -> bool;
	fn jj_3_r_441(&mut self) -> bool;
	fn jj_3_58(&mut self) -> bool;
	fn jj_3_59(&mut self) -> bool;
	fn jj_3_r_473(&mut self) -> bool;
	fn jj_3_r_365(&mut self) -> bool;
	fn jj_3_60(&mut self) -> bool;
	fn jj_3_r_161(&mut self) -> bool;
	fn jj_3_r_162(&mut self) -> bool;
	fn jj_3_r_484(&mut self) -> bool;
	fn jj_3_r_399(&mut self) -> bool;
	fn jj_3_r_412(&mut self) -> bool;
	fn jj_3_r_485(&mut self) -> bool;
	fn jj_3_61(&mut self) -> bool;
	fn jj_3_r_435(&mut self) -> bool;
	fn jj_3_r_131(&mut self) -> bool;
	fn jj_3_36(&mut self) -> bool;
	fn jj_3_r_363(&mut self) -> bool;
	fn jj_3_r_454(&mut self) -> bool;
	fn jj_3_r_476(&mut self) -> bool;
	fn jj_3_r_201(&mut self) -> bool;
	fn jj_3_r_469(&mut self) -> bool;
	fn jj_3_r_130(&mut self) -> bool;
	fn jj_3_r_398(&mut self) -> bool;
	fn jj_3_r_336(&mut self) -> bool;
	fn jj_3_r_460(&mut self) -> bool;
	fn jj_3_r_483(&mut self) -> bool;
	fn jj_3_r_253(&mut self) -> bool;
	fn jj_3_r_309(&mut self) -> bool;
	fn jj_3_r_488(&mut self) -> bool;
	fn jj_3_r_132(&mut self) -> bool;
	fn jj_3_r_358(&mut self) -> bool;
	fn jj_3_r_489(&mut self) -> bool;
	fn jj_3_r_138(&mut self) -> bool;
	fn jj_3_r_490(&mut self) -> bool;
	fn jj_3_r_491(&mut self) -> bool;
	fn jj_3_r_202(&mut self) -> bool;
	fn jj_3_r_391(&mut self) -> bool;
	fn jj_3_r_208(&mut self) -> bool;
	fn jj_3_r_392(&mut self) -> bool;
	fn jj_3_r_243(&mut self) -> bool;
	fn jj_3_r_209(&mut self) -> bool;
	fn jj_3_r_203(&mut self) -> bool;
	fn jj_3_r_210(&mut self) -> bool;
	fn jj_3_24(&mut self) -> bool;
	fn jj_3_74(&mut self) -> bool;
	fn jj_3_r_245(&mut self) -> bool;
	fn jj_3_r_99(&mut self) -> bool;
	fn jj_3_r_246(&mut self) -> bool;
	fn jj_3_r_337(&mut self) -> bool;
	fn jj_3_r_472(&mut self) -> bool;
	fn jj_3_r_364(&mut self) -> bool;
	fn jj_3_23(&mut self) -> bool;
	fn jj_3_62(&mut self) -> bool;
	fn jj_3_37(&mut self) -> bool;
	fn jj_3_r_252(&mut self) -> bool;
	fn jj_3_r_477(&mut self) -> bool;
	fn jj_3_r_373(&mut self) -> bool;
	fn jj_3_r_374(&mut self) -> bool;
	fn jj_3_r_110(&mut self) -> bool;
	fn jj_3_38(&mut self) -> bool;
	fn jj_3_r_424(&mut self) -> bool;
	fn jj_3_39(&mut self) -> bool;
	fn jj_3_r_404(&mut self) -> bool;
	fn jj_3_r_427(&mut self) -> bool;
	fn jj_3_r_428(&mut self) -> bool;
	fn jj_3_75(&mut self) -> bool;
	fn jj_3_r_429(&mut self) -> bool;
	fn jj_3_r_482(&mut self) -> bool;
	fn jj_3_r_217(&mut self) -> bool;
	fn jj_3_r_498(&mut self) -> bool;
	fn jj_3_25(&mut self) -> bool;
	fn jj_3_r_411(&mut self) -> bool;
	fn jj_3_r_501(&mut self) -> bool;
	fn jj_3_r_410(&mut self) -> bool;
	fn jj_3_r_502(&mut self) -> bool;
	fn jj_3_r_448(&mut self) -> bool;
	fn jj_3_r_449(&mut self) -> bool;
	fn jj_3_6(&mut self) -> bool;
	fn jj_3_r_338(&mut self) -> bool;
	fn jj_3_r_450(&mut self) -> bool;
	fn jj_3_r_90(&mut self) -> bool;
	fn jj_3_r_487(&mut self) -> bool;
	fn jj_3_r_148(&mut self) -> bool;
	fn jj_3_r_466(&mut self) -> bool;
	fn jj_3_r_480(&mut self) -> bool;
	fn jj_3_r_503(&mut self) -> bool;
	fn jj_3_r_500(&mut self) -> bool;
	fn jj_3_r_451(&mut self) -> bool;
	fn jj_3_r_508(&mut self) -> bool;
	fn jj_3_r_467(&mut self) -> bool;
	fn jj_3_r_481(&mut self) -> bool;
	fn jj_3_r_509(&mut self) -> bool;
	fn jj_3_r_510(&mut self) -> bool;
	fn jj_3_r_88(&mut self) -> bool;
	fn jj_3_r_145(&mut self) -> bool;
	fn jj_3_r_84(&mut self) -> bool;
	fn jj_3_r_146(&mut self) -> bool;
	fn jj_3_r_143(&mut self) -> bool;
	fn jj_3_r_478(&mut self) -> bool;
	fn jj_3_r_479(&mut self) -> bool;
	fn jj_3_26(&mut self) -> bool;
	fn jj_3_r_101(&mut self) -> bool;
	fn jj_3_r_355(&mut self) -> bool;
	fn jj_3_r_204(&mut self) -> bool;
	fn jj_3_r_247(&mut self) -> bool;
	fn jj_3_r_248(&mut self) -> bool;
	fn jj_3_r_382(&mut self) -> bool;
	fn jj_3_r_249(&mut self) -> bool;
	fn jj_3_r_486(&mut self) -> bool;
	fn jj_3_r_306(&mut self) -> bool;
	fn jj_3_r_307(&mut self) -> bool;
	fn jj_3_r_492(&mut self) -> bool;
	fn jj_3_r_250(&mut self) -> bool;
	fn jj_3_r_493(&mut self) -> bool;
	fn jj_3_r_494(&mut self) -> bool;
	fn jj_3_r_216(&mut self) -> bool;
	fn jj_3_r_495(&mut self) -> bool;
	fn jj_3_76(&mut self) -> bool;
	fn jj_3_r_496(&mut self) -> bool;
	fn jj_3_77(&mut self) -> bool;
	fn jj_3_r_144(&mut self) -> bool;
	fn jj_3_r_497(&mut self) -> bool;
	fn jj_3_r_259(&mut self) -> bool;
	fn jj_3_r_133(&mut self) -> bool;
	fn jj_3_78(&mut self) -> bool;
	fn jj_3_r_260(&mut self) -> bool;
	fn jj_3_r_317(&mut self) -> bool;
	fn jj_3_r_215(&mut self) -> bool;
	fn jj_3_r_102(&mut self) -> bool;
	fn jj_3_r_318(&mut self) -> bool;
	fn jj_3_27(&mut self) -> bool;
	fn jj_3_r_305(&mut self) -> bool;
	fn jj_3_r_409(&mut self) -> bool;
	fn jj_3_28(&mut self) -> bool;
	fn jj_3_r_147(&mut self) -> bool;
	fn jj_3_r_431(&mut self) -> bool;
	fn jj_3_r_499(&mut self) -> bool;
	fn jj_3_r_507(&mut self) -> bool;
	fn jj_3_r_214(&mut self) -> bool;
	fn jj_3_r_258(&mut self) -> bool;
	fn jj_3_r_237(&mut self) -> bool;
	fn jj_3_64(&mut self) -> bool;
	fn jj_3_r_294(&mut self) -> bool;
	fn jj_3_r_352(&mut self) -> bool;
	fn jj_3_r_442(&mut self) -> bool;
	fn jj_3_r_295(&mut self) -> bool;
	fn jj_3_r_353(&mut self) -> bool;
	fn jj_3_r_296(&mut self) -> bool;
	fn jj_3_r_308(&mut self) -> bool;
	fn jj_3_r_297(&mut self) -> bool;
	fn jj_3_r_461(&mut self) -> bool;
	fn jj_3_65(&mut self) -> bool;
	fn jj_3_r_462(&mut self) -> bool;
	fn jj_3_r_443(&mut self) -> bool;
	fn jj_3_40(&mut self) -> bool;
	fn jj_3_r_515(&mut self) -> bool;
	fn jj_3_r_432(&mut self) -> bool;
	fn jj_3_63(&mut self) -> bool;
	fn jj_3_r_433(&mut self) -> bool;
	fn jj_3_r_463(&mut self) -> bool;
	fn jj_3_r_316(&mut self) -> bool;
	fn jj_3_r_163(&mut self) -> bool;
	fn jj_3_r_434(&mut self) -> bool;
	fn jj_3_29(&mut self) -> bool;
	fn jj_3_r_354(&mut self) -> bool;
	fn jj_3_r_366(&mut self) -> bool;
	fn jj_3_r_444(&mut self) -> bool;
	fn jj_3_41(&mut self) -> bool;
	fn jj_3_30(&mut self) -> bool;
	fn jj_3_31(&mut self) -> bool;
	fn jj_3_r_445(&mut self) -> bool;
	fn jj_3_r_114(&mut self) -> bool;
	fn jj_3_r_115(&mut self) -> bool;
	fn jj_3_r_446(&mut self) -> bool;
	fn jj_3_r_104(&mut self) -> bool;
	fn jj_3_r_113(&mut self) -> bool;
	fn jj_3_r_165(&mut self) -> bool;
	fn jj_3_r_124(&mut self) -> bool;
	fn jj_3_79(&mut self) -> bool;
	fn jj_3_r_272(&mut self) -> bool;
	fn jj_3_r_464(&mut self) -> bool;
	fn jj_3_r_199(&mut self) -> bool;
	fn jj_3_r_241(&mut self) -> bool;
	fn jj_3_42(&mut self) -> bool;
	fn jj_3_r_183(&mut self) -> bool;
	fn jj_3_r_233(&mut self) -> bool;
	fn jj_3_r_236(&mut self) -> bool;
	fn jj_3_r_213(&mut self) -> bool;
	fn jj_3_r_289(&mut self) -> bool;
	fn jj_3_r_290(&mut self) -> bool;
	fn jj_3_r_254(&mut self) -> bool;
	fn jj_3_r_310(&mut self) -> bool;
	fn jj_3_r_339(&mut self) -> bool;
	fn jj_3_r_349(&mut self) -> bool;
	fn jj_3_r_504(&mut self) -> bool;
	fn jj_3_r_403(&mut self) -> bool;
	fn jj_3_r_425(&mut self) -> bool;
	fn jj_3_r_251(&mut self) -> bool;
	fn jj_3_r_426(&mut self) -> bool;
	fn jj_3_43(&mut self) -> bool;
	fn jj_3_r_98(&mut self) -> bool;
	fn jj_3_r_340(&mut self) -> bool;
	fn jj_3_r_362(&mut self) -> bool;
	fn jj_3_r_155(&mut self) -> bool;
	fn jj_3_13(&mut self) -> bool;
	fn jj_3_r_116(&mut self) -> bool;
	fn jj_3_r_395(&mut self) -> bool;
	fn jj_3_44(&mut self) -> bool;
	fn jj_3_80(&mut self) -> bool;
	fn jj_3_r_184(&mut self) -> bool;
	fn jj_3_r_415(&mut self) -> bool;
	fn jj_3_r_185(&mut self) -> bool;
	fn jj_3_r_341(&mut self) -> bool;
	fn jj_3_r_416(&mut self) -> bool;
	fn jj_3_r_186(&mut self) -> bool;
	fn jj_3_r_154(&mut self) -> bool;
	fn jj_3_r_187(&mut self) -> bool;
	fn jj_3_r_417(&mut self) -> bool;
	fn jj_3_r_188(&mut self) -> bool;
	fn jj_3_r_418(&mut self) -> bool;
	fn jj_3_r_189(&mut self) -> bool;
	fn jj_3_r_223(&mut self) -> bool;
	fn jj_3_r_190(&mut self) -> bool;
	fn jj_3_7(&mut self) -> bool;
	fn jj_3_r_224(&mut self) -> bool;
	fn jj_3_r_419(&mut self) -> bool;
	fn jj_3_r_191(&mut self) -> bool;
	fn jj_3_r_225(&mut self) -> bool;
	fn jj_3_8(&mut self) -> bool;
	fn jj_3_r_420(&mut self) -> bool;
	fn jj_3_9(&mut self) -> bool;
	fn jj_3_r_421(&mut self) -> bool;
	fn jj_3_r_262(&mut self) -> bool;
	fn jj_3_r_422(&mut self) -> bool;
	fn jj_3_10(&mut self) -> bool;
	fn jj_3_r_327(&mut self) -> bool;
	fn jj_3_r_85(&mut self) -> bool;
	fn jj_3_r_328(&mut self) -> bool;
	fn jj_3_11(&mut self) -> bool;
	fn jj_3_r_121(&mut self) -> bool;
	fn jj_3_r_87(&mut self) -> bool;
	fn jj_3_12(&mut self) -> bool;
	fn jj_3_r_197(&mut self) -> bool;
	fn jj_3_r_263(&mut self) -> bool;
	fn jj_3_r_342(&mut self) -> bool;
	fn jj_3_r_198(&mut self) -> bool;
	fn jj_3_r_329(&mut self) -> bool;
	fn jj_3_r_330(&mut self) -> bool;
	fn jj_3_r_226(&mut self) -> bool;
	fn jj_3_r_396(&mut self) -> bool;
	fn jj_3_r_438(&mut self) -> bool;
	fn jj_3_r_264(&mut self) -> bool;
	fn jj_3_r_452(&mut self) -> bool;
	fn jj_3_r_265(&mut self) -> bool;
	fn jj_3_r_397(&mut self) -> bool;
	fn jj_3_r_67(&mut self) -> bool;
	fn jj_3_r_423(&mut self) -> bool;
	fn jj_3_r_266(&mut self) -> bool;
	fn jj_3_r_453(&mut self) -> bool;
	fn jj_3_66(&mut self) -> bool;
	fn jj_3_r_511(&mut self) -> bool;
	fn jj_3_r_89(&mut self) -> bool;
	fn jj_3_r_468(&mut self) -> bool;
	fn jj_3_r_512(&mut self) -> bool;
	fn jj_3_32(&mut self) -> bool;
	fn jj_3_45(&mut self) -> bool;
	fn jj_3_r_267(&mut self) -> bool;
	fn jj_3_r_227(&mut self) -> bool;
	fn jj_3_r_228(&mut self) -> bool;
	fn jj_3_46(&mut self) -> bool;
	fn jj_3_r_229(&mut self) -> bool;
	fn jj_3_r_91(&mut self) -> bool;
	fn jj_3_r_269(&mut self) -> bool;
	fn jj_3_47(&mut self) -> bool;
	fn jj_3_r_270(&mut self) -> bool;
	fn jj_3_r_230(&mut self) -> bool;
	fn jj_3_48(&mut self) -> bool;
	fn jj_3_r_271(&mut self) -> bool;
	fn jj_3_r_439(&mut self) -> bool;
	fn jj_3_r_458(&mut self) -> bool;
	fn jj_consume_token(&mut self, kind: i32) -> crate::com::github::javaparser::token::Token;
	fn jj_scan_token(&mut self, kind: i32) -> bool;
	fn jj_ntk_f(&mut self) -> i32;
	fn jj_add_error_token(&mut self, kind: i32, pos: i32);
	/// Generate ParseException.
	/// @return new Exception object. Never <code>null</code>
	fn generate_parse_exception(&mut self) -> crate::com::github::javaparser::parse_exception::ParseException;
	/// @return Always <code>false</code>.
	fn trace_enabled(&self) -> bool;
	/// Enable tracing.
	fn enable_tracing(&self);
	/// Disable tracing.
	fn disable_tracing(&self);
	fn jj_rescan_token(&mut self) /* thrown(com.github.javaparser.GeneratedJavaParser.LookaheadSuccess) */;
	fn jj_save(&self, index: i32, xla: i32);
}

struct GeneratedJavaParser {
	base: GeneratedJavaParserBase,
	token_source: crate::com::github::javaparser::generated_java_parser_token_manager::GeneratedJavaParserTokenManager,
	jj_input_stream: crate::com::github::javaparser::simple_char_stream::SimpleCharStream,
	token: crate::com::github::javaparser::token::Token,
	jj_nt: crate::com::github::javaparser::token::Token,
	jj_ntk: i32,
	jj_scanpos: crate::com::github::javaparser::token::Token,
	jj_lastpos: crate::com::github::javaparser::token::Token,
	jj_la: i32,
	jj_looking_ahead: bool,
	jj_sem_l_a: bool,
	jj_gen: i32,
	jj_la1: &[i32],
	jj_2_rtns: &[crate::com::github::javaparser::generated_java_parser::JJCalls],
	jj_rescan: bool,
	jj_gc: i32,
	jj_ls: crate::com::github::javaparser::generated_java_parser::LookaheadSuccess,
	jj_expentries: java::util::List,
	jj_expentry: &[i32],
	jj_kind: i32,
	jj_lasttokens: &[i32],
	jj_endpos: i32,
}

impl GeneratedJavaParserBase for GeneratedJavaParser {
	fn get_token_source(&self) -> crate::com::github::javaparser::generated_java_parser_token_manager::GeneratedJavaParserTokenManager { self.token_source }
	/// Reinitialise.
	/// @param sDSL String representation to be parsed
	fn re_init(&mut self, s_d_s_l: &java::lang::String) { self.re_init(StringProvider::new(s_d_s_l)) }
	/* Returns the JavaParser specific token type of the last matched token */
	fn token(&self) -> crate::com::github::javaparser::java_token::JavaToken { self.token.javaToken }
	/// @return the next Token.
	fn get_next_token(&mut self) -> crate::com::github::javaparser::token::Token {
		if self.token.next != null {
			self.token = self.token.next;
		}else {self.token = self.token.next = self.token_source.get_next_token()?;
		}
		self.jj_ntk = -1;
		self.jj_gen += 1;
		return self.token;
	}
	/// @param index index to be retrieved
	/// @return the specific Token.
	fn get_token(&mut self, index: i32) -> crate::com::github::javaparser::token::Token {
		let mut t: Token = if self.jj_looking_ahead { self.jj_scanpos } else { self.token };
		for i in 0..index {
			if t.next == null {
				t.next = self.token_source.get_next_token()?;
			}
			t = t.next;
		}
		return t;
	}
	/// ////
	/* Resets the parser for reuse, gaining a little performance */
	fn reset(&mut self, provider: &crate::com::github::javaparser::provider::Provider) {
		self.re_init(provider);
		self.base.problems = ArrayList::new();
		self.get_token_source().reset();
	}
	/// Return the list of JavaParser specific tokens that have been encountered while parsing code using this parser.
	/// @return a list of tokens
	fn get_tokens(&self) -> java::util::List { self.get_token_source().get_tokens() }
	/* The collection of comments encountered */
	fn get_comments_collection(&self) -> crate::com::github::javaparser::ast::comments::comments_collection::CommentsCollection { self.get_token_source().get_comments_collection() }
	/* Reports a problem to the user */
	fn add_problem(&self, message: &java::lang::String) { self.base.problems.add(Problem::new(message, &self.token_range(), null)) }
	/* Returns a tokenRange that spans the last matched token */
	fn token_range(&self) -> crate::com::github::javaparser::token_range::TokenRange {
		if self.base.store_tokens {
			return TokenRange::new(&self.token(), &self.token());
		}
		unimplemented!();
	}
	/// Return a TokenRange spanning from begin to end
	fn range(&self, begin: &crate::com::github::javaparser::java_token::JavaToken, end: &crate::com::github::javaparser::java_token::JavaToken) -> crate::com::github::javaparser::token_range::TokenRange {
		if self.base.store_tokens {
			return TokenRange::new(begin, end);
		}
		unimplemented!();
	}
	/// Return a TokenRange spanning from begin to end
	fn range(&self, begin: &crate::com::github::javaparser::java_token::JavaToken, end: &crate::com::github::javaparser::java_token::JavaToken) -> crate::com::github::javaparser::token_range::TokenRange {
		if self.base.store_tokens {
			return TokenRange::new(begin, end);
		}
		unimplemented!();
	}
	/// Return a TokenRange spanning from begin to end
	fn range(&self, begin: &crate::com::github::javaparser::java_token::JavaToken, end: &crate::com::github::javaparser::java_token::JavaToken) -> crate::com::github::javaparser::token_range::TokenRange {
		if self.base.store_tokens {
			return TokenRange::new(begin, end);
		}
		unimplemented!();
	}
	/// Return a TokenRange spanning from begin to end
	fn range(&self, begin: &crate::com::github::javaparser::java_token::JavaToken, end: &crate::com::github::javaparser::java_token::JavaToken) -> crate::com::github::javaparser::token_range::TokenRange {
		if self.base.store_tokens {
			return TokenRange::new(begin, end);
		}
		unimplemented!();
	}
	/// @return secondChoice if firstChoice is JavaToken.UNKNOWN, otherwise firstChoice
	fn or_if_invalid(&self, first_choice: &crate::com::github::javaparser::java_token::JavaToken, second_choice: &crate::com::github::javaparser::java_token::JavaToken) -> crate::com::github::javaparser::java_token::JavaToken {
		if self.base.store_tokens {
			crate::com::github::javaparser::utils::utils::Utils::assert_not_null(first_choice)?;
			crate::com::github::javaparser::utils::utils::Utils::assert_not_null(second_choice)?;
			if first_choice.valid() || second_choice.invalid() {
				return first_choice;
			}
			return second_choice;
		}
		unimplemented!();
	}
	/// @return secondChoice if firstChoice is JavaToken.UNKNOWN, otherwise firstChoice
	fn or_if_invalid(&self, first_choice: &crate::com::github::javaparser::java_token::JavaToken, second_choice: &crate::com::github::javaparser::java_token::JavaToken) -> crate::com::github::javaparser::java_token::JavaToken {
		if self.base.store_tokens {
			crate::com::github::javaparser::utils::utils::Utils::assert_not_null(first_choice)?;
			crate::com::github::javaparser::utils::utils::Utils::assert_not_null(second_choice)?;
			if first_choice.valid() || second_choice.invalid() {
				return first_choice;
			}
			return second_choice;
		}
		unimplemented!();
	}
	/// Get the token that starts the NodeList l
	fn node_list_begin(&self, l: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::java_token::JavaToken {
		if !self.base.store_tokens || l.is_empty() {
			return crate::com::github::javaparser::java_token::INVALID;
		}
		return l.get(0).get_token_range().get().get_begin();
	}
	/* Sets the kind of the last matched token to newKind */
	fn set_token_kind(&self, new_kind: i32) { self.token().set_kind(new_kind) }
	/* Makes the parser keep a list of tokens */
	fn set_store_tokens(&mut self, store_tokens: bool) {
		self.base.storeTokens = store_tokens;
		self.get_token_source().set_store_tokens(store_tokens);
	}
	/* Called from within a catch block to skip forward to a known token,
	        and report the occurred exception as a problem. */
	fn recover(&self, recovery_token_type: i32, p: &crate::com::github::javaparser::parse_exception::ParseException) -> crate::com::github::javaparser::token_range::TokenRange {
		let mut begin: JavaToken = null;
		if p.currentToken != null {
			begin = self.token();
		}
		let mut t: Token;
		loop {
			t = self.get_next_token();
			if !(t.kind != recovery_token_type && t.kind != EOF) {
				break;
			}
		}
		let end: JavaToken = self.token();
		let mut token_range: TokenRange = null;
		if begin != null && end != null {
			token_range = self.range(begin, end);
		}
		self.base.problems.add(Problem::new(&self.make_message_for_parse_exception(p), token_range, p));
		return token_range;
	}
	/* Called from within a catch block to skip forward to a known token,
	        and report the occurred exception as a problem. */
	fn recover_statement(&self, recovery_token_type: i32, l_brace_type: i32, r_brace_type: i32, p: &crate::com::github::javaparser::parse_exception::ParseException) -> crate::com::github::javaparser::token_range::TokenRange {
		let mut begin: JavaToken = null;
		if p.currentToken != null {
			begin = self.token();
		}
		let mut level: i32 = 0;
		let mut t: Token;
		loop {
			let next_token: Token = self.get_token(1);
			if next_token != null && next_token.kind == r_brace_type && level == 0 {
				let token_range: TokenRange = self.range(begin, &self.token());
				self.base.problems.add(Problem::new(&self.make_message_for_parse_exception(p), token_range, p));
				return token_range;
			}
			t = self.get_next_token();
			if t.kind == l_brace_type {
				level += 1;
			} else if t.kind == r_brace_type {
				level -= 1;
			}
			if !(!(t.kind == recovery_token_type && level == 0) && t.kind != EOF) {
				break;
			}
		}
		let end: JavaToken = self.token();
		let mut token_range: TokenRange = null;
		if begin != null && end != null {
			token_range = self.range(begin, end);
		}
		self.base.problems.add(Problem::new(&self.make_message_for_parse_exception(p), token_range, p));
		return token_range;
	}
	/// Quickly create a new, empty, NodeList
	fn empty_node_list<T>(&self) -> crate::com::github::javaparser::ast::node_list::NodeList { NodeList::new() }
	/// Add obj to list and return it. Create a new list if list is null
	fn add<T>(&self, list: &mut crate::com::github::javaparser::ast::node_list::NodeList, obj: T) -> crate::com::github::javaparser::ast::node_list::NodeList {
		if list == null {
			list = NodeList::new();
		}
		list.add(obj);
		return list;
	}
	/// Add obj to list only when list is not null
	fn add_when_not_null<T>(&self, list: &crate::com::github::javaparser::ast::node_list::NodeList, obj: T) -> crate::com::github::javaparser::ast::node_list::NodeList {
		if obj == null {
			return list;
		}
		return self.add(list, obj);
	}
	/// Add obj to list at position pos
	fn prepend<T>(&self, list: &mut crate::com::github::javaparser::ast::node_list::NodeList, obj: T) -> crate::com::github::javaparser::ast::node_list::NodeList {
		if list == null {
			list = NodeList::new();
		}
		list.add_first(obj);
		return list;
	}
	/// Add obj to list and return it. Create a new list if list is null
	fn add<T>(&self, list: &mut crate::com::github::javaparser::ast::node_list::NodeList, obj: T) -> crate::com::github::javaparser::ast::node_list::NodeList {
		if list == null {
			list = NodeList::new();
		}
		list.add(obj);
		return list;
	}
	/// Propagate expansion of the range on the right to the parent. This is necessary when the right border of the child
	/// is determining the right border of the parent (i.e., the child is the last element of the parent). In this case
	/// when we "enlarge" the child we should enlarge also the parent.
	fn propagate_range_growth_on_right(&self, node: &crate::com::github::javaparser::ast::node::Node, end_node: &crate::com::github::javaparser::ast::node::Node) {
		if self.base.store_tokens {
			node.get_parent_node().ifPresent(|node_parent| {
				let is_child_on_the_right_border_of_parent: bool = node.get_token_range().get().get_end().equals(&node_parent.get_token_range().get().get_end());
				if is_child_on_the_right_border_of_parent {
					self.propagate_range_growth_on_right(node_parent, end_node);
				}
			});
			node.set_token_range(&self.range(node, end_node));
		}
	}
	/// Workaround for rather complex ambiguity that lambda's create
	fn generate_lambda(&self, ret: &mut crate::com::github::javaparser::ast::expr::expression::Expression, lambda_body: &crate::com::github::javaparser::ast::stmt::statement::Statement) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		if java::lang::instance_of::<EnclosedExpr>(ret) {
			let inner: Expression = (ret as EnclosedExpr).get_inner();
			let id: SimpleName = (inner as NameExpr).get_name();
			let params: NodeList<Parameter> = self.add(NodeList::new(), Parameter::new(&id.get_token_range().orElse(null), NodeList::new(), NodeList::new(), UnknownType::new(), false, NodeList::new(), id));
			ret = LambdaExpr::new(&self.range(ret, lambda_body), params, lambda_body, true);
		} else if java::lang::instance_of::<NameExpr>(ret) {
			let id: SimpleName = (ret as NameExpr).get_name();
			let params: NodeList<Parameter> = self.add(NodeList::new(), Parameter::new(&ret.get_token_range().orElse(null), NodeList::new(), NodeList::new(), UnknownType::new(), false, NodeList::new(), id));
			ret = LambdaExpr::new(&self.range(ret, lambda_body), params, lambda_body, false);
		} else if java::lang::instance_of::<LambdaExpr>(ret) {
			(ret as LambdaExpr).set_body(lambda_body)?;
			self.propagate_range_growth_on_right(ret, lambda_body);
		} else if java::lang::instance_of::<CastExpr>(ret) {
			let cast_expr: CastExpr = ret as CastExpr;
			let inner: Expression = self.generate_lambda(&cast_expr.get_expression(), lambda_body)?;
			cast_expr.set_expression(inner)?;
			self.propagate_range_growth_on_right(cast_expr, inner);
		} else {
			self.add_problem("Failed to parse lambda expression! Please create an issue at https://github.com/javaparser/javaparser/issues");
		}
		return ret;
	}
	/// Throws together an ArrayCreationExpr from a lot of pieces
	fn juggle_array_creation(&self, range: &crate::com::github::javaparser::token_range::TokenRange, level_ranges: &java::util::List, r#type: &crate::com::github::javaparser::ast::r#type::r#type::Type, dimensions: &crate::com::github::javaparser::ast::node_list::NodeList, array_annotations: &java::util::List, array_initializer_expr: &crate::com::github::javaparser::ast::expr::array_initializer_expr::ArrayInitializerExpr) -> crate::com::github::javaparser::ast::expr::array_creation_expr::ArrayCreationExpr {
		let levels: NodeList<ArrayCreationLevel> = NodeList::new();
		for i in 0..array_annotations.size() {
			levels.add(ArrayCreationLevel::new(&level_ranges.get(i), &dimensions.get(i), &array_annotations.get(i)));
		}
		return ArrayCreationExpr::new(range, r#type, levels, array_initializer_expr);
	}
	/// Throws together a Type, taking care of all the array brackets
	fn juggle_array_type(&self, partial_type: &crate::com::github::javaparser::ast::r#type::r#type::Type, additional_brackets: &java::util::List) -> crate::com::github::javaparser::ast::r#type::r#type::Type {
		let partial_parts: Pair<Type, List> = crate::com::github::javaparser::ast::r#type::array_type::ArrayType::unwrap_array_types(partial_type);
		let element_type: Type = partial_parts.a;
		let left_most_brackets: List = partial_parts.b;
		return crate::com::github::javaparser::ast::r#type::array_type::ArrayType::wrap_in_array_types(element_type, additional_brackets, left_most_brackets).clone();
	}
	/// This is the code from ParseException.initialise, modified to be more horizontal.
	fn make_message_for_parse_exception(&self, exception: &crate::com::github::javaparser::parse_exception::ParseException) -> java::lang::String {
		/* final */ let sb: StringBuilder = StringBuilder::new("Parse error. Found ");
		/* final */ let expected: StringBuilder = StringBuilder::new();
		let mut max_expected_token_sequence_length: i32 = 0;
		let sorted_options: TreeSet = TreeSet::new();
		for i in 0..exception.expectedTokenSequences.length {
			if max_expected_token_sequence_length < exception.expectedTokenSequences[i].length {
				max_expected_token_sequence_length = exception.expectedTokenSequences[i].length;
			}
			for j in 0..exception.expectedTokenSequences[i].length {
				sorted_options.add(exception.tokenImage[exception.expectedTokenSequences[i][j]]);
			}
		}
		for option in sorted_options {
			expected.append(" ").append(option);
		}
		let mut token: Token = exception.currentToken.next;
		for i in 0..max_expected_token_sequence_length {
			let token_text: String = token.image;
			let mut escaped_token_text: String = ParseException::add_escapes(token_text);
			if i != 0 {
				sb.append(" ");
			}
			if token.kind == 0 {
				sb.append(exception.tokenImage[0]);
				break;
			}
			escaped_token_text = "\"" + escaped_token_text + "\"";
			let image: String = exception.tokenImage[token.kind];
			if image.equals(escaped_token_text) {
				sb.append(image);
			} else {
				sb.append(" ").append(escaped_token_text).append(" ").append(image);
			}
			token = token.next;
		}
		if exception.expectedTokenSequences.length != 0 {
			let num_expected_tokens: i32 = exception.expectedTokenSequences.length;
			sb.append(", expected").append(if num_expected_tokens == 1 { "" } else { " one of " }).append(&expected.toString());
		}
		return sb.toString();
	}
	/// Converts a NameExpr or a FieldAccessExpr scope to a Name.
	fn scope_to_name(&self, scope: &crate::com::github::javaparser::ast::expr::expression::Expression) -> crate::com::github::javaparser::ast::expr::name::Name {
		if scope.is_name_expr() {
			let simple_name: SimpleName = scope.as_name_expr()?.get_name();
			return Name::new(&simple_name.get_token_range().orElse(null), null, &simple_name.get_identifier());
		}
		if scope.is_field_access_expr() {
			let field_access_expr: FieldAccessExpr = scope.as_field_access_expr()?;
			return Name::new(&field_access_expr.get_token_range().orElse(null), &self.scope_to_name(&field_access_expr.get_scope())?, &field_access_expr.get_name().get_identifier());
		}
		return Err(IllegalStateException::new("Unexpected expression type: " + scope.getClass().getSimpleName()));
	}
	fn unquote(&self, s: &java::lang::String) -> java::lang::String { s.substring(1, s.length() - 1) }
	fn un_triple_quote(&self, s: &java::lang::String) -> java::lang::String {
		let mut start: i32 = 3;
		// Skip over the first end of line too:
		if s.charAt(start) == '\r' {
			start += 1;
		}
		if s.charAt(start) == '\n' {
			start += 1;
		}
		return s.substring(start, s.length() - 3);
	}
	fn set_yield_supported(&self) { self.get_token_source().set_yield_supported() }
	fn type_declarations_for_cu(&self, body_declarations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let types: NodeList<TypeDeclaration<?>> = self.empty_node_list();
		// special needs to be done. Just return the declarations cast to type declarations.
		if body_declarations.stream().allMatch(BodyDeclaration::isTypeDeclaration) {
			for body_declaration in body_declarations {
				types.add(&body_declaration.as_type_declaration()?);
			}
			return types;
		}
		// If the above return wasn't hit, then this is a compact class declaration, so the type declaration for the
		// implicit class must be created manually and all the found body declarations added as children of that.
		// We also know at this point that at least one body declaration exists, otherwise allMatch would have matched
		// the empty list.
		let compact_class: ClassOrInterfaceDeclaration = ClassOrInterfaceDeclaration::new(NodeList<Modifier>::new(), false, "$COMPACT_CLASS");
		let maybe_starting_range: Optional = body_declarations.get(0).get_token_range();
		let maybe_end_range: Optional = body_declarations.get(body_declarations.size() - 1).get_token_range();
		if maybe_starting_range.isPresent() && maybe_end_range.isPresent() {
			let begin: JavaToken = maybe_starting_range.get().get_begin();
			let end: JavaToken = maybe_end_range.get().get_end();
			let token_range: TokenRange = TokenRange::new(begin, end);
			compact_class.set_token_range(token_range);
		}
		compact_class.set_compact(true);
		compact_class.add_modifier(crate::com::github::javaparser::ast::modifier::Keyword::Final);
		for body_declaration in body_declarations {
			compact_class.add_member(body_declaration);
		}
		types.add(compact_class);
		return types;
	}
}

impl GeneratedJavaParser for GeneratedJavaParser {
	/* Returns the last matched token */
	fn get_current_token(&self) -> crate::com::github::javaparser::token::Token { self.token }
	/* Changes the amount by which the horizontal position is increased when a tab character is encountered.
	        One by default.*/
	fn set_tab_size(&mut self, size: i32) { self.jj_input_stream.set_tab_size(size) }
	fn compilation_unit(&mut self) -> crate::com::github::javaparser::ast::compilation_unit::CompilationUnit {
		let mut package_declaration: PackageDeclaration = null;
		let mut imports: NodeList<ImportDeclaration> = self.empty_node_list();
		let mut r#in: ImportDeclaration = null;
		let mut body_declarations: NodeList<BodyDeclaration<?>> = self.empty_node_list();
		let mut modifier: ModifierHolder;
		let mut body_declaration: BodyDeclaration<?> = null;
		let mut module: ModuleDeclaration = null;
		let r0 = 'try0: {
			'label_1: while true {
				if self.jj_2_1(2) {} else {
					break 'label_1;
				}
				match self.jj_consume_token(SEMICOLON) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
			}
			if self.jj_2_2(2147483647) {
				package_declaration = match self.package_declaration() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
			} else {
				;
			}
			'label_2: while true {
				match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
					ABSTRACT => {
					},
					ASSERT => {
					},
					BOOLEAN => {
					},
					BYTE => {
					},
					CHAR => {
					},
					CLASS => {
					},
					_DEFAULT => {
					},
					DOUBLE => {
					},
					ENUM => {
					},
					FINAL => {
					},
					FLOAT => {
					},
					IMPORT => {
					},
					INT => {
					},
					INTERFACE => {
					},
					LONG => {
					},
					NATIVE => {
					},
					NON_SEALED => {
					},
					PERMITS => {
					},
					PRIVATE => {
					},
					PROTECTED => {
					},
					PUBLIC => {
					},
					RECORD => {
					},
					SEALED => {
					},
					SHORT => {
					},
					STATIC => {
					},
					STRICTFP => {
					},
					SYNCHRONIZED => {
					},
					TRANSIENT => {
					},
					VOID => {
					},
					VOLATILE => {
					},
					YIELD => {
					},
					REQUIRES => {
					},
					TO => {
					},
					WITH => {
					},
					OPEN => {
					},
					OPENS => {
					},
					USES => {
					},
					MODULE => {
					},
					EXPORTS => {
					},
					PROVIDES => {
					},
					TRANSITIVE => {
					},
					WHEN => {
					},
					IDENTIFIER => {
					},
					SEMICOLON => {
					},
					AT => {
					},
					LT => {
					},
					UNNAMED_PLACEHOLDER => {
					},
					_ => {
						self.jj_la1[0] = self.jj_gen;
						break 'label_2;
					}
				}
				match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
					IMPORT => {
						r#in = match self.import_declaration() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
						imports = self.add(imports, r#in);
					},
					ABSTRACT => {
					},
					ASSERT => {
					},
					BOOLEAN => {
					},
					BYTE => {
					},
					CHAR => {
					},
					CLASS => {
					},
					_DEFAULT => {
					},
					DOUBLE => {
					},
					ENUM => {
					},
					FINAL => {
					},
					FLOAT => {
					},
					INT => {
					},
					INTERFACE => {
					},
					LONG => {
					},
					NATIVE => {
					},
					NON_SEALED => {
					},
					PERMITS => {
					},
					PRIVATE => {
					},
					PROTECTED => {
					},
					PUBLIC => {
					},
					RECORD => {
					},
					SEALED => {
					},
					SHORT => {
					},
					STATIC => {
					},
					STRICTFP => {
					},
					SYNCHRONIZED => {
					},
					TRANSIENT => {
					},
					VOID => {
					},
					VOLATILE => {
					},
					YIELD => {
					},
					REQUIRES => {
					},
					TO => {
					},
					WITH => {
					},
					OPEN => {
					},
					OPENS => {
					},
					USES => {
					},
					MODULE => {
					},
					EXPORTS => {
					},
					PROVIDES => {
					},
					TRANSITIVE => {
					},
					WHEN => {
					},
					IDENTIFIER => {
					},
					SEMICOLON => {
					},
					AT => {
					},
					LT => {
					},
					UNNAMED_PLACEHOLDER => {
						modifier = match self.modifiers() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
						match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
							CLASS => {
							},
							INTERFACE => {
								body_declaration = match self.class_or_interface_declaration(modifier) {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
								body_declarations = self.add(body_declarations, body_declaration);
							},
							RECORD => {
								body_declaration = match self.record_declaration(modifier) {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
								body_declarations = self.add(body_declarations, body_declaration);
							},
							ENUM => {
								body_declaration = match self.enum_declaration(modifier) {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
								body_declarations = self.add(body_declarations, body_declaration);
							},
							AT => {
								body_declaration = match self.annotation_type_declaration(modifier) {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
								body_declarations = self.add(body_declarations, body_declaration);
							},
							OPEN => {
							},
							MODULE => {
								module = match self.module_declaration(modifier) {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							ASSERT => {
							},
							BOOLEAN => {
							},
							BYTE => {
							},
							CHAR => {
							},
							DOUBLE => {
							},
							FLOAT => {
							},
							INT => {
							},
							LONG => {
							},
							PERMITS => {
							},
							SEALED => {
							},
							SHORT => {
							},
							STRICTFP => {
							},
							VOID => {
							},
							YIELD => {
							},
							REQUIRES => {
							},
							TO => {
							},
							WITH => {
							},
							OPENS => {
							},
							USES => {
							},
							EXPORTS => {
							},
							PROVIDES => {
							},
							TRANSITIVE => {
							},
							WHEN => {
							},
							IDENTIFIER => {
							},
							LT => {
							},
							UNNAMED_PLACEHOLDER => {
								body_declaration = match self.compact_class_member(modifier) {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
								body_declarations = self.add(body_declarations, body_declaration);
							},
							SEMICOLON => {
								match self.jj_consume_token(SEMICOLON) {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							_ => {
								self.jj_la1[1] = self.jj_gen;
								match self.jj_consume_token(-1) {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
								break 'try0 Err(ParseException::new());
							}
						}
					},
					_ => {
						self.jj_la1[2] = self.jj_gen;
						self.jj_consume_token(-1)?;
						return Err(ParseException::new());
					}
				}
			}
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				0 => {
					self.jj_consume_token(0)?;
				},
				CTRL_Z => {
					self.jj_consume_token(CTRL_Z)?;
				},
				_ => {
					self.jj_la1[3] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
			let types: NodeList<TypeDeclaration<?>> = self.type_declarations_for_cu(body_declarations);
			{
				if "" != null {
					return CompilationUnit::new(&self.range(&self.token_source.get_home_token(), &self.token()), package_declaration, imports, types, module);
				}
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<ParseException>(e) => {
				self.recover(EOF, e);
				/* final */ let compilation_unit: CompilationUnit = CompilationUnit::new(&self.range(&self.token_source.get_home_token(), &self.token()), null, NodeList<ImportDeclaration>::new(), NodeList<TypeDeclaration<?>>::new(), null);
				compilation_unit.set_parsed(Parsedness::Unparsable);
				{
					if "" != null {
						return compilation_unit;
					}
				}
			},
			Err(_) => (),
			Ok(_) => (),
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Parses a compact class member (JEP 512) - either a method or field at the top level.
	/// This is used when parsing compact source files with implicit classes.
	fn compact_class_member(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration {
		let mut member: BodyDeclaration<?>;
		if self.jj_2_3(2147483647) {
			member = self.field_declaration(modifier)?;
		} else {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				ASSERT => {
				},
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				DOUBLE => {
				},
				ENUM => {
				},
				FLOAT => {
				},
				INT => {
				},
				LONG => {
				},
				PERMITS => {
				},
				RECORD => {
				},
				SEALED => {
				},
				SHORT => {
				},
				STRICTFP => {
				},
				VOID => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				IDENTIFIER => {
				},
				AT => {
				},
				LT => {
				},
				UNNAMED_PLACEHOLDER => {
					member = self.method_declaration(modifier)?;
				},
				_ => {
					self.jj_la1[4] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
		}
		{
			if "" != null {
				return member;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-7.html#jls-7.4.1
	/// <pre>{@code
	/// PackageDeclaration:
	/// {PackageModifier} package Identifier {. Identifier} ;
	/// PackageModifier:
	/// Annotation
	/// }</pre>
	fn package_declaration(&mut self) -> crate::com::github::javaparser::ast::package_declaration::PackageDeclaration {
		let mut annotations: NodeList<AnnotationExpr> = NodeList<AnnotationExpr>::new();
		let mut name: Name;
		let mut begin: JavaToken = crate::com::github::javaparser::java_token::INVALID;
		let mut ann: AnnotationExpr;
		'label_3: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				AT => {
				},
				_ => {
					self.jj_la1[5] = self.jj_gen;
					break 'label_3;
				}
			}
			ann = self.annotation()?;
			annotations = self.add(annotations, ann);
			begin = self.or_if_invalid(begin, ann);
		}
		self.jj_consume_token(PACKAGE)?;
		begin = self.or_if_invalid(begin, &self.token());
		name = self.name()?;
		self.jj_consume_token(SEMICOLON)?;
		{
			if "" != null {
				return PackageDeclaration::new(&self.range(begin, &self.token()), annotations, name);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Import declaration types are not differentiated in the class hierarchy.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-7.html#jls-7.5
	/// <pre>{@code
	/// ImportDeclaration:
	/// SingleTypeImportDeclaration
	/// TypeImportOnDemandDeclaration
	/// SingleStaticImportDeclaration
	/// StaticImportOnDemandDeclaration
	/// }</pre>
	/// Note that the JLS terminology "On Demand" and JavaParser terminology "Asterisk" are equivalent
	/// <pre>{@code
	/// SingleTypeImportDeclaration:
	/// import TypeName ;
	/// TypeImportOnDemandDeclaration:
	/// import PackageOrTypeName . * ;
	/// SingleStaticImportDeclaration:
	/// import static TypeName . Identifier ;
	/// StaticImportOnDemandDeclaration:
	/// import static TypeName . * ;
	/// }</pre>
	fn import_declaration(&mut self) -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration {
		let mut name: Name;
		let mut is_static: bool = false;
		let mut is_asterisk: bool = false;
		let mut is_module: bool = false;
		let mut begin: JavaToken;
		self.jj_consume_token(IMPORT)?;
		begin = self.token();
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			STATIC => {
				self.jj_consume_token(STATIC)?;
				is_static = true;
			},
			_ => {
				self.jj_la1[6] = self.jj_gen;
				;
			}
		}
		if self.jj_2_4(3) {
			self.jj_consume_token(MODULE)?;
			is_module = true;
			name = self.name()?;
		} else {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				ASSERT => {
				},
				ENUM => {
				},
				PERMITS => {
				},
				RECORD => {
				},
				SEALED => {
				},
				STRICTFP => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				IDENTIFIER => {
				},
				UNNAMED_PLACEHOLDER => {
					name = self.name()?;
				},
				_ => {
					self.jj_la1[7] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
		}
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			DOT => {
				self.jj_consume_token(DOT)?;
				self.jj_consume_token(STAR)?;
				is_asterisk = true;
			},
			_ => {
				self.jj_la1[8] = self.jj_gen;
				;
			}
		}
		self.jj_consume_token(SEMICOLON)?;
		{
			if "" != null {
				return ImportDeclaration::new(&self.range(begin, &self.token()), name, is_static, is_asterisk, is_module);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/*
	 * Modifiers. We match all modifiers in a single rule to reduce the chances of
	 * syntax errors for simple modifier mistakes. It will also enable us to give
	 * better error messages.
	 * Class Modifiers: https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.1.1
	 * <pre>{@code
	 *     ClassModifier:
	 *         (one of)
	 *         Annotation public protected private
	 *         abstract static final strictfp
	 * }</pre>
	 * Field Modifiers: https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.3.1
	 * <pre>{@code
	 *     FieldModifier:
	 *         (one of)
	 *         Annotation public protected private
	 *         static final transient volatile
	 * }</pre>
	 * Method Modifiers: https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.4.3
	 * <pre>{@code
	 *     MethodModifier:
	 *         (one of)
	 *         Annotation public protected private
	 *         abstract static final synchronized native strictfp
	 * }</pre>
	 * Constructor Modifiers: https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.8.3
	 * <pre>{@code
	 *     ConstructorModifier:
	 *         (one of)
	 *         Annotation public protected private
	 * }</pre>
	 */
	fn modifiers(&mut self) -> crate::com::github::javaparser::modifier_holder::ModifierHolder {
		let mut begin: JavaToken = crate::com::github::javaparser::java_token::INVALID;
		let modifiers: NodeList<Modifier> = NodeList<Modifier>::new();
		let mut annotations: NodeList<AnnotationExpr> = NodeList<AnnotationExpr>::new();
		let mut ann: AnnotationExpr;
		'label_4: while true {
			if self.jj_2_5(2) {} else {
				break 'label_4;
			}
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				PUBLIC => {
					self.jj_consume_token(PUBLIC)?;
					self.add(modifiers, Modifier::new(&self.token_range(), crate::com::github::javaparser::ast::modifier::Keyword::Public));
					begin = self.or_if_invalid(begin, &self.token());
				},
				STATIC => {
					self.jj_consume_token(STATIC)?;
					self.add(modifiers, Modifier::new(&self.token_range(), crate::com::github::javaparser::ast::modifier::Keyword::Static));
					begin = self.or_if_invalid(begin, &self.token());
				},
				PROTECTED => {
					self.jj_consume_token(PROTECTED)?;
					self.add(modifiers, Modifier::new(&self.token_range(), crate::com::github::javaparser::ast::modifier::Keyword::Protected));
					begin = self.or_if_invalid(begin, &self.token());
				},
				PRIVATE => {
					self.jj_consume_token(PRIVATE)?;
					self.add(modifiers, Modifier::new(&self.token_range(), crate::com::github::javaparser::ast::modifier::Keyword::Private));
					begin = self.or_if_invalid(begin, &self.token());
				},
				FINAL => {
					self.jj_consume_token(FINAL)?;
					self.add(modifiers, Modifier::new(&self.token_range(), crate::com::github::javaparser::ast::modifier::Keyword::Final));
					begin = self.or_if_invalid(begin, &self.token());
				},
				ABSTRACT => {
					self.jj_consume_token(ABSTRACT)?;
					self.add(modifiers, Modifier::new(&self.token_range(), crate::com::github::javaparser::ast::modifier::Keyword::Abstract));
					begin = self.or_if_invalid(begin, &self.token());
				},
				SYNCHRONIZED => {
					self.jj_consume_token(SYNCHRONIZED)?;
					self.add(modifiers, Modifier::new(&self.token_range(), crate::com::github::javaparser::ast::modifier::Keyword::Synchronized));
					begin = self.or_if_invalid(begin, &self.token());
				},
				NATIVE => {
					self.jj_consume_token(NATIVE)?;
					self.add(modifiers, Modifier::new(&self.token_range(), crate::com::github::javaparser::ast::modifier::Keyword::Native));
					begin = self.or_if_invalid(begin, &self.token());
				},
				TRANSIENT => {
					self.jj_consume_token(TRANSIENT)?;
					self.add(modifiers, Modifier::new(&self.token_range(), crate::com::github::javaparser::ast::modifier::Keyword::Transient));
					begin = self.or_if_invalid(begin, &self.token());
				},
				VOLATILE => {
					self.jj_consume_token(VOLATILE)?;
					self.add(modifiers, Modifier::new(&self.token_range(), crate::com::github::javaparser::ast::modifier::Keyword::Volatile));
					begin = self.or_if_invalid(begin, &self.token());
				},
				STRICTFP => {
					self.jj_consume_token(STRICTFP)?;
					self.add(modifiers, Modifier::new(&self.token_range(), crate::com::github::javaparser::ast::modifier::Keyword::Strictfp));
					begin = self.or_if_invalid(begin, &self.token());
				},
				TRANSITIVE => {
					self.jj_consume_token(TRANSITIVE)?;
					self.add(modifiers, Modifier::new(&self.token_range(), crate::com::github::javaparser::ast::modifier::Keyword::Transitive));
					begin = self.or_if_invalid(begin, &self.token());
				},
				_DEFAULT => {
					self.jj_consume_token(_DEFAULT)?;
					self.add(modifiers, Modifier::new(&self.token_range(), crate::com::github::javaparser::ast::modifier::Keyword::Default));
					begin = self.or_if_invalid(begin, &self.token());
				},
				SEALED => {
					self.jj_consume_token(SEALED)?;
					self.add(modifiers, Modifier::new(&self.token_range(), crate::com::github::javaparser::ast::modifier::Keyword::Sealed));
					begin = self.or_if_invalid(begin, &self.token());
				},
				NON_SEALED => {
					self.jj_consume_token(NON_SEALED)?;
					self.add(modifiers, Modifier::new(&self.token_range(), crate::com::github::javaparser::ast::modifier::Keyword::NonSealed));
					begin = self.or_if_invalid(begin, &self.token());
				},
				AT => {
					ann = self.annotation()?;
					annotations = self.add(annotations, ann);
					begin = self.or_if_invalid(begin, ann);
				},
				_ => {
					self.jj_la1[9] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
		}
		{
			if "" != null {
				return ModifierHolder::new(begin, modifiers, annotations);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/*
	 * Declaration syntax follows.
	 */
	/// <strong>
	/// Note that this grammar is deliberately permissive. As a result, this grammar allows any combinations of
	/// class/interface and extends/implements (e.g. an interface implementing an interface).
	/// </strong>
	/// Validations of these combinations are handled at the same time as validating language features used.
	/// Also note that JavaParser handles the hierarchy/specialisations of classes, interfaces, and enums differently to the JLS.
	/// <ul>
	/// <li>This {@code ClassOrInterfaceDeclaration} refers to the {@code NormalClassDeclaration} and {@code NormalInterfaceDeclaration},</li>
	/// <li>while {@code AnnotationTypeDeclaration}, {@code EnumDeclaration}, and {@code RecordDeclaration} are handled separately within this grammar.</li>
	/// </ul>
	/// https://docs.oracle.com/javase/specs/jls/se17/html/jls-8.html#jls-8.1
	/// <pre>{@code
	/// ClassDeclaration:
	/// NormalClassDeclaration
	/// EnumDeclaration
	/// RecordDeclaration
	/// NormalClassDeclaration:
	/// {ClassModifier} class TypeIdentifier [TypeParameters] [Superclass] [Superinterfaces] ClassBody
	/// }</pre>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.1
	/// <pre>{@code
	/// InterfaceDeclaration:
	/// NormalInterfaceDeclaration
	/// AnnotationTypeDeclaration
	/// NormalInterfaceDeclaration:
	/// {InterfaceModifier} interface TypeIdentifier [TypeParameters] [ExtendsInterfaces] InterfaceBody
	/// }</pre>
	fn class_or_interface_declaration(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::body::class_or_interface_declaration::ClassOrInterfaceDeclaration {
		let mut is_interface: bool;
		let mut name: SimpleName;
		let mut type_par: RangedList<TypeParameter> = RangedList<TypeParameter>::new(&self.empty_node_list());
		let mut ext_list: NodeList<ClassOrInterfaceType> = self.empty_node_list();
		let mut imp_list: NodeList<ClassOrInterfaceType> = self.empty_node_list();
		let mut permits_list: NodeList<ClassOrInterfaceType> = self.empty_node_list();
		let mut members: NodeList<BodyDeclaration<?>> = self.empty_node_list();
		let mut begin: JavaToken = modifier.begin;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			CLASS => {
				self.jj_consume_token(CLASS)?;
				is_interface = false;
			},
			INTERFACE => {
				self.jj_consume_token(INTERFACE)?;
				is_interface = true;
			},
			_ => {
				self.jj_la1[10] = self.jj_gen;
				self.jj_consume_token(-1)?;
				return Err(ParseException::new());
			}
		}
		begin = self.or_if_invalid(begin, &self.token());
		name = self.simple_name()?;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			LT => {
				type_par = self.type_parameters()?;
			},
			_ => {
				self.jj_la1[11] = self.jj_gen;
				;
			}
		}
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			EXTENDS => {
				ext_list = self.extends_list()?;
			},
			_ => {
				self.jj_la1[12] = self.jj_gen;
				;
			}
		}
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			IMPLEMENTS => {
				imp_list = self.implements_list()?;
			},
			_ => {
				self.jj_la1[13] = self.jj_gen;
				;
			}
		}
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			PERMITS => {
				permits_list = self.permits_list()?;
			},
			_ => {
				self.jj_la1[14] = self.jj_gen;
				;
			}
		}
		members = self.class_or_interface_body()?;
		{
			if "" != null {
				return ClassOrInterfaceDeclaration::new(&self.range(begin, &self.token()), modifier.modifiers, modifier.annotations, is_interface, name, type_par.list, ext_list, imp_list, permits_list, members);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se17/html/jls-8.html#jls-8.10
	/// <pre>{@code
	/// RecordDeclaration:
	/// {ClassModifier} `record` TypeIdentifier [TypeParameters]
	/// RecordHeader [ClassImplements] RecordBody
	/// RecordHeader:
	/// `(` [RecordComponentList] `)`
	/// RecordComponentList:
	/// RecordComponent { `,` RecordComponent}
	/// RecordComponent:
	/// {RecordComponentModifier} UnannType Identifier
	/// VariableArityRecordComponent
	/// VariableArityRecordComponent:
	/// {RecordComponentModifier} UnannType {Annotation} `...` Identifier
	/// RecordComponentModifier:
	/// Annotation
	/// RecordBody:
	/// `{` {RecordBodyDeclaration} `}`
	/// RecordBodyDeclaration:
	/// ClassBodyDeclaration
	/// CompactConstructorDeclaration
	/// CompactConstructorDeclaration:
	/// {ConstructorModifier} SimpleTypeName ConstructorBody
	/// }</pre>
	fn record_declaration(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::body::record_declaration::RecordDeclaration {
		let mut name: SimpleName;
		let mut parameters: Pair<NodeList<Parameter>, ReceiverParameter>;
		let mut type_par: RangedList<TypeParameter> = RangedList<TypeParameter>::new(&self.empty_node_list());
		let mut imp_list: NodeList<ClassOrInterfaceType> = self.empty_node_list();
		let mut members: NodeList<BodyDeclaration<?>> = self.empty_node_list();
		let mut begin: JavaToken = modifier.begin;
		self.jj_consume_token(RECORD)?;
		begin = self.or_if_invalid(begin, &self.token());
		name = self.simple_name()?;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			LT => {
				type_par = self.type_parameters()?;
			},
			_ => {
				self.jj_la1[15] = self.jj_gen;
				;
			}
		}
		parameters = self.parameters()?;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			IMPLEMENTS => {
				imp_list = self.implements_list()?;
			},
			_ => {
				self.jj_la1[16] = self.jj_gen;
				;
			}
		}
		members = self.record_body()?;
		{
			if "" != null {
				return RecordDeclaration::new(&self.range(begin, &self.token()), modifier.modifiers, modifier.annotations, name, parameters.a, type_par.list, imp_list, members, parameters.b);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.1.4
	/// <pre>{@code
	/// Superclass:
	/// extends ClassType
	/// }</pre>
	/// For convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.3
	/// <pre>{@code
	/// ClassOrInterfaceType:
	/// ClassType
	/// InterfaceType
	/// ClassType:
	/// {Annotation} TypeIdentifier [TypeArguments]
	/// PackageName . {Annotation} TypeIdentifier [TypeArguments]
	/// ClassOrInterfaceType . {Annotation} TypeIdentifier [TypeArguments]
	/// InterfaceType:
	/// ClassType
	/// }</pre>
	fn extends_list(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let mut extends_more_than_one: bool = false;
		let ret: NodeList<ClassOrInterfaceType> = NodeList<ClassOrInterfaceType>::new();
		let mut cit: ClassOrInterfaceType;
		self.jj_consume_token(EXTENDS)?;
		cit = self.annotated_class_or_interface_type()?;
		ret.add(cit);
		'label_5: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				COMMA => {
				},
				_ => {
					self.jj_la1[17] = self.jj_gen;
					break 'label_5;
				}
			}
			self.jj_consume_token(COMMA)?;
			cit = self.annotated_class_or_interface_type()?;
			ret.add(cit);
			extends_more_than_one = true;
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.1.5
	/// <pre>{@code
	/// Superinterfaces:
	/// implements InterfaceTypeList
	/// InterfaceTypeList:
	/// InterfaceType {, InterfaceType}
	/// }</pre>
	/// For convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.3
	/// <pre>{@code
	/// ClassOrInterfaceType:
	/// ClassType
	/// InterfaceType
	/// ClassType:
	/// {Annotation} TypeIdentifier [TypeArguments]
	/// PackageName . {Annotation} TypeIdentifier [TypeArguments]
	/// ClassOrInterfaceType . {Annotation} TypeIdentifier [TypeArguments]
	/// InterfaceType:
	/// ClassType
	/// }</pre>
	fn implements_list(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let ret: NodeList<ClassOrInterfaceType> = NodeList<ClassOrInterfaceType>::new();
		let mut cit: ClassOrInterfaceType;
		self.jj_consume_token(IMPLEMENTS)?;
		cit = self.annotated_class_or_interface_type()?;
		ret.add(cit);
		'label_6: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				COMMA => {
				},
				_ => {
					self.jj_la1[18] = self.jj_gen;
					break 'label_6;
				}
			}
			self.jj_consume_token(COMMA)?;
			cit = self.annotated_class_or_interface_type()?;
			ret.add(cit);
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.1.5
	/// <pre>{@code
	/// ClassPermits:
	/// permits TypeName {, TypeName}
	/// }</pre>
	/// For convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.3
	/// <pre>{@code
	/// ClassOrInterfaceType:
	/// ClassType
	/// InterfaceType
	/// ClassType:
	/// {Annotation} TypeIdentifier [TypeArguments]
	/// PackageName . {Annotation} TypeIdentifier [TypeArguments]
	/// ClassOrInterfaceType . {Annotation} TypeIdentifier [TypeArguments]
	/// InterfaceType:
	/// ClassType
	/// }</pre>
	fn permits_list(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let ret: NodeList<ClassOrInterfaceType> = NodeList<ClassOrInterfaceType>::new();
		let mut cit: ClassOrInterfaceType;
		self.jj_consume_token(PERMITS)?;
		cit = self.annotated_class_or_interface_type()?;
		ret.add(cit);
		'label_7: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				COMMA => {
				},
				_ => {
					self.jj_la1[19] = self.jj_gen;
					break 'label_7;
				}
			}
			self.jj_consume_token(COMMA)?;
			cit = self.annotated_class_or_interface_type()?;
			ret.add(cit);
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.9
	/// <pre>{@code
	/// EnumDeclaration:
	/// {ClassModifier} enum TypeIdentifier [Superinterfaces] EnumBody
	/// }</pre>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.9.1
	/// <pre>{@code
	/// EnumBody:
	/// { [EnumConstantList] [,] [EnumBodyDeclarations] }
	/// EnumConstantList:
	/// EnumConstant {, EnumConstant}
	/// EnumConstant:
	/// {EnumConstantModifier} Identifier [( [ArgumentList] )] [ClassBody]
	/// EnumConstantModifier:
	/// Annotation
	/// }</pre>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.9.2
	/// <pre>{@code
	/// EnumBodyDeclarations:
	/// ; {ClassBodyDeclaration}
	/// }</pre>
	fn enum_declaration(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::body::enum_declaration::EnumDeclaration {
		let mut name: SimpleName;
		let mut imp_list: NodeList<ClassOrInterfaceType> = self.empty_node_list();
		let mut entry: EnumConstantDeclaration;
		let entries: NodeList<EnumConstantDeclaration> = self.empty_node_list();
		let mut member: BodyDeclaration<?>;
		let mut members: NodeList<BodyDeclaration<?>> = self.empty_node_list();
		let mut begin: JavaToken = modifier.begin;
		self.jj_consume_token(ENUM)?;
		begin = self.or_if_invalid(begin, &self.token());
		name = self.simple_name()?;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			IMPLEMENTS => {
				imp_list = self.implements_list()?;
			},
			_ => {
				self.jj_la1[20] = self.jj_gen;
				;
			}
		}
		self.jj_consume_token(LBRACE)?;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			ASSERT => {
			},
			ENUM => {
			},
			PERMITS => {
			},
			RECORD => {
			},
			SEALED => {
			},
			STRICTFP => {
			},
			YIELD => {
			},
			REQUIRES => {
			},
			TO => {
			},
			WITH => {
			},
			OPEN => {
			},
			OPENS => {
			},
			USES => {
			},
			MODULE => {
			},
			EXPORTS => {
			},
			PROVIDES => {
			},
			TRANSITIVE => {
			},
			WHEN => {
			},
			IDENTIFIER => {
			},
			AT => {
			},
			UNNAMED_PLACEHOLDER => {
				entry = self.enum_constant_declaration()?;
				entries.add(entry);
				'label_8: while true {
					if self.jj_2_6(2) {} else {
						break 'label_8;
					}
					self.jj_consume_token(COMMA)?;
					entry = self.enum_constant_declaration()?;
					entries.add(entry);
				}
			},
			_ => {
				self.jj_la1[21] = self.jj_gen;
				;
			}
		}
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			COMMA => {
				self.jj_consume_token(COMMA)?;
			},
			_ => {
				self.jj_la1[22] = self.jj_gen;
				;
			}
		}
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			SEMICOLON => {
				self.jj_consume_token(SEMICOLON)?;
				'label_9: while true {
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						ABSTRACT => {
						},
						ASSERT => {
						},
						BOOLEAN => {
						},
						BYTE => {
						},
						CHAR => {
						},
						CLASS => {
						},
						_DEFAULT => {
						},
						DOUBLE => {
						},
						ENUM => {
						},
						FINAL => {
						},
						FLOAT => {
						},
						INT => {
						},
						INTERFACE => {
						},
						LONG => {
						},
						NATIVE => {
						},
						NON_SEALED => {
						},
						PERMITS => {
						},
						PRIVATE => {
						},
						PROTECTED => {
						},
						PUBLIC => {
						},
						RECORD => {
						},
						SEALED => {
						},
						SHORT => {
						},
						STATIC => {
						},
						STRICTFP => {
						},
						SYNCHRONIZED => {
						},
						TRANSIENT => {
						},
						VOID => {
						},
						VOLATILE => {
						},
						YIELD => {
						},
						REQUIRES => {
						},
						TO => {
						},
						WITH => {
						},
						OPEN => {
						},
						OPENS => {
						},
						USES => {
						},
						MODULE => {
						},
						EXPORTS => {
						},
						PROVIDES => {
						},
						TRANSITIVE => {
						},
						WHEN => {
						},
						IDENTIFIER => {
						},
						LBRACE => {
						},
						SEMICOLON => {
						},
						AT => {
						},
						LT => {
						},
						UNNAMED_PLACEHOLDER => {
						},
						_ => {
							self.jj_la1[23] = self.jj_gen;
							break 'label_9;
						}
					}
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						ABSTRACT => {
						},
						ASSERT => {
						},
						BOOLEAN => {
						},
						BYTE => {
						},
						CHAR => {
						},
						CLASS => {
						},
						_DEFAULT => {
						},
						DOUBLE => {
						},
						ENUM => {
						},
						FINAL => {
						},
						FLOAT => {
						},
						INT => {
						},
						INTERFACE => {
						},
						LONG => {
						},
						NATIVE => {
						},
						NON_SEALED => {
						},
						PERMITS => {
						},
						PRIVATE => {
						},
						PROTECTED => {
						},
						PUBLIC => {
						},
						RECORD => {
						},
						SEALED => {
						},
						SHORT => {
						},
						STATIC => {
						},
						STRICTFP => {
						},
						SYNCHRONIZED => {
						},
						TRANSIENT => {
						},
						VOID => {
						},
						VOLATILE => {
						},
						YIELD => {
						},
						REQUIRES => {
						},
						TO => {
						},
						WITH => {
						},
						OPEN => {
						},
						OPENS => {
						},
						USES => {
						},
						MODULE => {
						},
						EXPORTS => {
						},
						PROVIDES => {
						},
						TRANSITIVE => {
						},
						WHEN => {
						},
						IDENTIFIER => {
						},
						LBRACE => {
						},
						AT => {
						},
						LT => {
						},
						UNNAMED_PLACEHOLDER => {
							member = self.class_or_interface_body_declaration()?;
							members = self.add(members, member);
						},
						SEMICOLON => {
							self.jj_consume_token(SEMICOLON)?;
						},
						_ => {
							self.jj_la1[24] = self.jj_gen;
							self.jj_consume_token(-1)?;
							return Err(ParseException::new());
						}
					}
				}
			},
			_ => {
				self.jj_la1[25] = self.jj_gen;
				;
			}
		}
		self.jj_consume_token(RBRACE)?;
		{
			if "" != null {
				return EnumDeclaration::new(&self.range(begin, &self.token()), modifier.modifiers, modifier.annotations, name, imp_list, entries, members);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Note that the {@code EnumConstantModifier} is defined as an {@code Annotation}.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.9.1
	/// <pre>{@code
	/// EnumConstant:
	/// {EnumConstantModifier} Identifier [( [ArgumentList] )] [ClassBody]
	/// EnumConstantModifier:
	/// Annotation
	/// }</pre>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.9.2
	/// <pre>{@code
	/// EnumBodyDeclarations:
	/// ; {ClassBodyDeclaration}
	/// }</pre>
	fn enum_constant_declaration(&mut self) -> crate::com::github::javaparser::ast::body::enum_constant_declaration::EnumConstantDeclaration {
		let mut annotations: NodeList<AnnotationExpr> = NodeList<AnnotationExpr>::new();
		let mut ann: AnnotationExpr;
		let mut name: SimpleName;
		let mut args: NodeList<Expression> = self.empty_node_list();
		let mut class_body: NodeList<BodyDeclaration<?>> = self.empty_node_list();
		let mut begin: JavaToken = crate::com::github::javaparser::java_token::INVALID;
		'label_10: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				AT => {
				},
				_ => {
					self.jj_la1[26] = self.jj_gen;
					break 'label_10;
				}
			}
			ann = self.annotation()?;
			annotations = self.add(annotations, ann);
			begin = self.or_if_invalid(begin, ann);
		}
		name = self.simple_name()?;
		begin = self.or_if_invalid(begin, &self.token());
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			LPAREN => {
				args = self.arguments()?;
			},
			_ => {
				self.jj_la1[27] = self.jj_gen;
				;
			}
		}
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			LBRACE => {
				class_body = self.class_or_interface_body()?;
			},
			_ => {
				self.jj_la1[28] = self.jj_gen;
				;
			}
		}
		{
			if "" != null {
				return EnumConstantDeclaration::new(&self.range(begin, &self.token()), annotations, name, args, class_body);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// If the list inside the returned RangedList is null, there are no brackets.
	/// If it is empty, there are brackets, but nothing is in them <>.
	/// The normal case is that it contains TypeParameters, like <A, B, C>.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.1.2
	/// <pre>{@code
	/// TypeParameters:
	/// < TypeParameterList >
	/// TypeParameterList:
	/// TypeParameter {, TypeParameter}
	/// }</pre>
	/// For Convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.4
	/// <pre>{@code
	/// TypeParameter:
	/// {TypeParameterModifier} TypeIdentifier [TypeBound]
	/// TypeParameterModifier:
	/// Annotation
	/// TypeBound:
	/// extends TypeVariable
	/// extends ClassOrInterfaceType {AdditionalBound}
	/// AdditionalBound:
	/// & InterfaceType
	/// }</pre>
	fn type_parameters(&mut self) -> crate::com::github::javaparser::ranged_list::RangedList {
		let ret: RangedList<TypeParameter> = RangedList<TypeParameter>::new(NodeList<TypeParameter>::new());
		let mut tp: TypeParameter;
		let mut annotations: NodeList<AnnotationExpr>;
		self.jj_consume_token(LT)?;
		ret.begin_at(&self.token());
		annotations = self.annotations()?;
		tp = self.type_parameter(annotations)?;
		ret.add(tp);
		annotations = null;
		'label_11: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				COMMA => {
				},
				_ => {
					self.jj_la1[29] = self.jj_gen;
					break 'label_11;
				}
			}
			self.jj_consume_token(COMMA)?;
			annotations = self.annotations()?;
			tp = self.type_parameter(annotations)?;
			ret.add(tp);
			annotations = null;
		}
		self.jj_consume_token(GT)?;
		ret.end_at(&self.token());
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Note that the {@code TypeParameterModifier} is defined as an {@code Annotation}.
	/// Note that the annotations are passed as a parameter to this grammar entry.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.4
	/// <pre>{@code
	/// TypeParameter:
	/// {TypeParameterModifier} TypeIdentifier [TypeBound]
	/// TypeParameterModifier:
	/// Annotation
	/// TypeBound:
	/// extends TypeVariable
	/// extends ClassOrInterfaceType {AdditionalBound}
	/// AdditionalBound:
	/// & InterfaceType
	/// }</pre>
	fn type_parameter(&mut self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::type_parameter::TypeParameter {
		let mut name: SimpleName;
		let mut type_bound: NodeList<ClassOrInterfaceType> = self.empty_node_list();
		let mut begin: JavaToken;
		// Annotations are passed as a parameter to this grammar entry.
		name = self.simple_name()?;
		begin = self.token();
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			EXTENDS => {
				type_bound = self.type_bound()?;
			},
			_ => {
				self.jj_la1[30] = self.jj_gen;
				;
			}
		}
		{
			if "" != null {
				return TypeParameter::new(&self.range(begin, &self.token()), name, type_bound, annotations);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.4
	/// <pre>{@code
	/// TypeBound:
	/// extends TypeVariable
	/// extends ClassOrInterfaceType {AdditionalBound}
	/// AdditionalBound:
	/// & InterfaceType
	/// }</pre>
	/// For Convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.3
	/// <pre>{@code
	/// ClassOrInterfaceType:
	/// ClassType
	/// InterfaceType
	/// ClassType:
	/// {Annotation} TypeIdentifier [TypeArguments]
	/// PackageName . {Annotation} TypeIdentifier [TypeArguments]
	/// ClassOrInterfaceType . {Annotation} TypeIdentifier [TypeArguments]
	/// InterfaceType:
	/// ClassType
	/// TypeVariable:
	/// {Annotation} TypeIdentifier
	/// }</pre>
	fn type_bound(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let ret: NodeList<ClassOrInterfaceType> = self.empty_node_list();
		let mut cit: ClassOrInterfaceType;
		self.jj_consume_token(EXTENDS)?;
		cit = self.annotated_class_or_interface_type()?;
		ret.add(cit);
		'label_12: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				BIT_AND => {
				},
				_ => {
					self.jj_la1[31] = self.jj_gen;
					break 'label_12;
				}
			}
			self.jj_consume_token(BIT_AND)?;
			cit = self.annotated_class_or_interface_type()?;
			ret.add(cit);
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.1.6
	/// <pre>{@code
	/// ClassBody:
	/// { {ClassBodyDeclaration} }
	/// ClassBodyDeclaration:
	/// ClassMemberDeclaration
	/// InstanceInitializer
	/// StaticInitializer
	/// ConstructorDeclaration
	/// ClassMemberDeclaration:
	/// FieldDeclaration
	/// MethodDeclaration
	/// ClassDeclaration
	/// InterfaceDeclaration
	/// ;
	/// }</pre>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.1.4
	/// <pre>{@code
	/// InterfaceBody:
	/// { {InterfaceMemberDeclaration} }
	/// InterfaceMemberDeclaration:
	/// ConstantDeclaration
	/// InterfaceMethodDeclaration
	/// ClassDeclaration
	/// InterfaceDeclaration
	/// ;
	/// }</pre>
	fn class_or_interface_body(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let ret: NodeList<BodyDeclaration<?>> = self.empty_node_list();
		let mut member: BodyDeclaration;
		self.jj_consume_token(LBRACE)?;
		'label_13: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				ABSTRACT => {
				},
				ASSERT => {
				},
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				CLASS => {
				},
				_DEFAULT => {
				},
				DOUBLE => {
				},
				ENUM => {
				},
				FINAL => {
				},
				FLOAT => {
				},
				INT => {
				},
				INTERFACE => {
				},
				LONG => {
				},
				NATIVE => {
				},
				NON_SEALED => {
				},
				PERMITS => {
				},
				PRIVATE => {
				},
				PROTECTED => {
				},
				PUBLIC => {
				},
				RECORD => {
				},
				SEALED => {
				},
				SHORT => {
				},
				STATIC => {
				},
				STRICTFP => {
				},
				SYNCHRONIZED => {
				},
				TRANSIENT => {
				},
				VOID => {
				},
				VOLATILE => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				IDENTIFIER => {
				},
				LBRACE => {
				},
				SEMICOLON => {
				},
				AT => {
				},
				LT => {
				},
				UNNAMED_PLACEHOLDER => {
				},
				_ => {
					self.jj_la1[32] = self.jj_gen;
					break 'label_13;
				}
			}
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				ABSTRACT => {
				},
				ASSERT => {
				},
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				CLASS => {
				},
				_DEFAULT => {
				},
				DOUBLE => {
				},
				ENUM => {
				},
				FINAL => {
				},
				FLOAT => {
				},
				INT => {
				},
				INTERFACE => {
				},
				LONG => {
				},
				NATIVE => {
				},
				NON_SEALED => {
				},
				PERMITS => {
				},
				PRIVATE => {
				},
				PROTECTED => {
				},
				PUBLIC => {
				},
				RECORD => {
				},
				SEALED => {
				},
				SHORT => {
				},
				STATIC => {
				},
				STRICTFP => {
				},
				SYNCHRONIZED => {
				},
				TRANSIENT => {
				},
				VOID => {
				},
				VOLATILE => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				IDENTIFIER => {
				},
				LBRACE => {
				},
				AT => {
				},
				LT => {
				},
				UNNAMED_PLACEHOLDER => {
					member = self.class_or_interface_body_declaration()?;
					ret.add(member);
				},
				SEMICOLON => {
					self.jj_consume_token(SEMICOLON)?;
				},
				_ => {
					self.jj_la1[33] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
		}
		self.jj_consume_token(RBRACE)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Everything that can go into a "regular" class or interface declaration,
	/// can also (usually) be included within a record.
	/// Exceptions to this are handled within the validators.
	/// Note: This is HEAVILY based on ClassOrInterfaceBody() and ClassOrInterfaceBodyDeclaration(),
	/// and there may be some scope/potential to optimise this and merge some parts together.
	/// https://docs.oracle.com/javase/specs/jls/se16/html/jls-8.html#jls-8.10.2
	fn record_body(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let ret: NodeList<BodyDeclaration<?>> = self.empty_node_list();
		let mut member: BodyDeclaration;
		self.jj_consume_token(LBRACE)?;
		'label_14: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				ABSTRACT => {
				},
				ASSERT => {
				},
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				CLASS => {
				},
				_DEFAULT => {
				},
				DOUBLE => {
				},
				ENUM => {
				},
				FINAL => {
				},
				FLOAT => {
				},
				INT => {
				},
				INTERFACE => {
				},
				LONG => {
				},
				NATIVE => {
				},
				NON_SEALED => {
				},
				PERMITS => {
				},
				PRIVATE => {
				},
				PROTECTED => {
				},
				PUBLIC => {
				},
				RECORD => {
				},
				SEALED => {
				},
				SHORT => {
				},
				STATIC => {
				},
				STRICTFP => {
				},
				SYNCHRONIZED => {
				},
				TRANSIENT => {
				},
				VOID => {
				},
				VOLATILE => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				IDENTIFIER => {
				},
				LBRACE => {
				},
				SEMICOLON => {
				},
				AT => {
				},
				LT => {
				},
				UNNAMED_PLACEHOLDER => {
				},
				_ => {
					self.jj_la1[34] = self.jj_gen;
					break 'label_14;
				}
			}
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				ABSTRACT => {
				},
				ASSERT => {
				},
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				CLASS => {
				},
				_DEFAULT => {
				},
				DOUBLE => {
				},
				ENUM => {
				},
				FINAL => {
				},
				FLOAT => {
				},
				INT => {
				},
				INTERFACE => {
				},
				LONG => {
				},
				NATIVE => {
				},
				NON_SEALED => {
				},
				PERMITS => {
				},
				PRIVATE => {
				},
				PROTECTED => {
				},
				PUBLIC => {
				},
				RECORD => {
				},
				SEALED => {
				},
				SHORT => {
				},
				STATIC => {
				},
				STRICTFP => {
				},
				SYNCHRONIZED => {
				},
				TRANSIENT => {
				},
				VOID => {
				},
				VOLATILE => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				IDENTIFIER => {
				},
				LBRACE => {
				},
				AT => {
				},
				LT => {
				},
				UNNAMED_PLACEHOLDER => {
					member = self.record_body_declaration()?;
					ret.add(member);
				},
				SEMICOLON => {
					self.jj_consume_token(SEMICOLON)?;
				},
				_ => {
					self.jj_la1[35] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
		}
		self.jj_consume_token(RBRACE)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Almost identical to ClassOrInterfaceBodyDeclaration, but:
	/// - with a CompactConstructorDeclaration
	/// As a result, there may be some scope/potential to optimize this and merge some parts together.
	/// https://docs.oracle.com/javase/specs/jls/se16/html/jls-8.html#jls-8.10.2
	/// <pre>{@code
	/// RecordBody:
	/// { {RecordBodyDeclaration} }
	/// RecordBodyDeclaration:
	/// ClassBodyDeclaration
	/// CompactConstructorDeclaration
	/// }</pre>
	/// For convenience:
	/// https://docs.oracle.com/javase/specs/jls/se16/html/jls-8.html#jls-8.10.2
	/// <pre>{@code
	/// ClassBodyDeclaration:
	/// ClassMemberDeclaration
	/// InstanceInitializer
	/// StaticInitializer
	/// ConstructorDeclaration
	/// ClassMemberDeclaration:
	/// FieldDeclaration
	/// MethodDeclaration
	/// ClassDeclaration
	/// InterfaceDeclaration
	/// ;
	/// }</pre>
	fn record_body_declaration(&mut self) -> crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration {
		let mut modifiers: ModifierHolder;
		let mut ret: BodyDeclaration<?>;
		if self.jj_2_13(2) {
			ret = self.initializer_declaration()?;
		} else {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				ABSTRACT => {
				},
				ASSERT => {
				},
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				CLASS => {
				},
				_DEFAULT => {
				},
				DOUBLE => {
				},
				ENUM => {
				},
				FINAL => {
				},
				FLOAT => {
				},
				INT => {
				},
				INTERFACE => {
				},
				LONG => {
				},
				NATIVE => {
				},
				NON_SEALED => {
				},
				PERMITS => {
				},
				PRIVATE => {
				},
				PROTECTED => {
				},
				PUBLIC => {
				},
				RECORD => {
				},
				SEALED => {
				},
				SHORT => {
				},
				STATIC => {
				},
				STRICTFP => {
				},
				SYNCHRONIZED => {
				},
				TRANSIENT => {
				},
				VOID => {
				},
				VOLATILE => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				IDENTIFIER => {
				},
				AT => {
				},
				LT => {
				},
				UNNAMED_PLACEHOLDER => {
					// Just get all the modifiers out of the way. If you want to do
					// more checks, pass the modifiers down to the member
					modifiers = self.modifiers()?;
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						CLASS => {
						},
						INTERFACE => {
							ret = self.class_or_interface_declaration(modifiers)?;
						},
						_ => {
							self.jj_la1[36] = self.jj_gen;
							if self.jj_2_7(2147483647) {
								ret = self.enum_declaration(modifiers)?;
							} else if self.jj_2_8(2147483647) {
								ret = self.record_declaration(modifiers)?;
							} else if self.jj_2_9(2147483647) {
								ret = self.annotation_type_declaration(modifiers)?;
							} else if self.jj_2_10(2147483647) {
								ret = self.compact_constructor_declaration(modifiers)?;
							} else if self.jj_2_11(2147483647) {
								ret = self.constructor_declaration(modifiers)?;
							} else if self.jj_2_12(2147483647) {
								ret = self.field_declaration(modifiers)?;
							} else {
								match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
									ASSERT => {
									},
									BOOLEAN => {
									},
									BYTE => {
									},
									CHAR => {
									},
									DOUBLE => {
									},
									ENUM => {
									},
									FLOAT => {
									},
									INT => {
									},
									LONG => {
									},
									PERMITS => {
									},
									RECORD => {
									},
									SEALED => {
									},
									SHORT => {
									},
									STRICTFP => {
									},
									VOID => {
									},
									YIELD => {
									},
									REQUIRES => {
									},
									TO => {
									},
									WITH => {
									},
									OPEN => {
									},
									OPENS => {
									},
									USES => {
									},
									MODULE => {
									},
									EXPORTS => {
									},
									PROVIDES => {
									},
									TRANSITIVE => {
									},
									WHEN => {
									},
									IDENTIFIER => {
									},
									AT => {
									},
									LT => {
									},
									UNNAMED_PLACEHOLDER => {
										ret = self.method_declaration(modifiers)?;
									},
									_ => {
										self.jj_la1[37] = self.jj_gen;
										self.jj_consume_token(-1)?;
										return Err(ParseException::new());
									}
								}
							}
						}
					}
				},
				_ => {
					self.jj_la1[38] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://openjdk.java.net/jeps/359#Grammar
	/// <pre>{@code
	/// CompactConstructorDeclaration:
	/// {Annotation} {ConstructorModifier} [TypeParameters] SimpleTypeName
	/// [Throws] ConstructorBody
	/// }</pre>
	fn compact_constructor_declaration(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::body::compact_constructor_declaration::CompactConstructorDeclaration {
		let mut type_parameters: RangedList<TypeParameter> = RangedList<TypeParameter>::new(&self.empty_node_list());
		let mut name: SimpleName;
		let parameters: Pair<NodeList<Parameter>, ReceiverParameter> = Pair<NodeList<Parameter>, ReceiverParameter>::new(&self.empty_node_list(), null);
		let mut throws_: NodeList<ReferenceType> = self.empty_node_list();
		let mut stmts: NodeList<Statement> = self.empty_node_list();
		let mut begin: JavaToken = modifier.begin;
		let mut block_begin: JavaToken = crate::com::github::javaparser::java_token::INVALID;
		let mut throw_type: ReferenceType;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			LT => {
				type_parameters = self.type_parameters()?;
				begin = self.or_if_invalid(begin, &type_parameters.range.get_begin());
			},
			_ => {
				self.jj_la1[39] = self.jj_gen;
				;
			}
		}
		// Modifiers matched in the caller
		name = self.simple_name()?;
		begin = self.or_if_invalid(begin, &type_parameters.range.get_begin());
		begin = self.or_if_invalid(begin, &self.token());
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			THROWS => {
				self.jj_consume_token(THROWS)?;
				throw_type = self.annotated_reference_type()?;
				throws_ = self.add(throws_, throw_type);
				'label_15: while true {
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						COMMA => {
						},
						_ => {
							self.jj_la1[40] = self.jj_gen;
							break 'label_15;
						}
					}
					self.jj_consume_token(COMMA)?;
					throw_type = self.annotated_reference_type()?;
					throws_ = self.add(throws_, throw_type);
				}
			},
			_ => {
				self.jj_la1[41] = self.jj_gen;
				;
			}
		}
		self.jj_consume_token(LBRACE)?;
		block_begin = self.token();
		stmts = self.statements()?;
		self.jj_consume_token(RBRACE)?;
		{
			if "" != null {
				return CompactConstructorDeclaration::new(&self.range(begin, &self.token()), modifier.modifiers, modifier.annotations, type_parameters.list, name, throws_, BlockStmt::new(&self.range(block_begin, &self.token()), stmts));
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Note that {@code ClassDeclaration} and {@code InterfaceDeclaration} (in the JLS) include enum and annotation declarations.
	/// Note that {@code InstanceInitializer} and {@code StaticInitializer} are treated as an {@code Initializer} with an
	/// optional {@code static} modifier in JavaParser.
	/// TODO: Investigate the {@code ClassBodyDeclaration} parts existing within an interface - is permitting this a potential problem?
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.1.6
	/// <pre>{@code
	/// ClassBody:
	/// { {ClassBodyDeclaration} }
	/// ClassBodyDeclaration:
	/// ClassMemberDeclaration
	/// InstanceInitializer
	/// StaticInitializer
	/// ConstructorDeclaration
	/// ClassMemberDeclaration:
	/// FieldDeclaration
	/// MethodDeclaration
	/// ClassDeclaration
	/// InterfaceDeclaration
	/// ;
	/// }</pre>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.1.4
	/// <pre>{@code
	/// InterfaceBody:
	/// { {InterfaceMemberDeclaration} }
	/// InterfaceMemberDeclaration:
	/// ConstantDeclaration
	/// InterfaceMethodDeclaration
	/// ClassDeclaration
	/// InterfaceDeclaration
	/// ;
	/// }</pre>
	fn class_or_interface_body_declaration(&mut self) -> crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration {
		let mut modifiers: ModifierHolder;
		let mut ret: BodyDeclaration<?>;
		if self.jj_2_19(2) {
			ret = self.initializer_declaration()?;
		} else {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				ABSTRACT => {
				},
				ASSERT => {
				},
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				CLASS => {
				},
				_DEFAULT => {
				},
				DOUBLE => {
				},
				ENUM => {
				},
				FINAL => {
				},
				FLOAT => {
				},
				INT => {
				},
				INTERFACE => {
				},
				LONG => {
				},
				NATIVE => {
				},
				NON_SEALED => {
				},
				PERMITS => {
				},
				PRIVATE => {
				},
				PROTECTED => {
				},
				PUBLIC => {
				},
				RECORD => {
				},
				SEALED => {
				},
				SHORT => {
				},
				STATIC => {
				},
				STRICTFP => {
				},
				SYNCHRONIZED => {
				},
				TRANSIENT => {
				},
				VOID => {
				},
				VOLATILE => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				IDENTIFIER => {
				},
				AT => {
				},
				LT => {
				},
				UNNAMED_PLACEHOLDER => {
					// Just get all the modifiers out of the way. If you want to do
					// more checks, pass the modifiers down to the member
					modifiers = self.modifiers()?;
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						CLASS => {
						},
						INTERFACE => {
							ret = self.class_or_interface_declaration(modifiers)?;
						},
						_ => {
							self.jj_la1[42] = self.jj_gen;
							if self.jj_2_14(2147483647) {
								ret = self.record_declaration(modifiers)?;
							} else if self.jj_2_15(2147483647) {
								ret = self.enum_declaration(modifiers)?;
							} else if self.jj_2_16(2147483647) {
								ret = self.annotation_type_declaration(modifiers)?;
							} else if self.jj_2_17(2147483647) {
								ret = self.constructor_declaration(modifiers)?;
							} else if self.jj_2_18(2147483647) {
								ret = self.field_declaration(modifiers)?;
							} else {
								match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
									ASSERT => {
									},
									BOOLEAN => {
									},
									BYTE => {
									},
									CHAR => {
									},
									DOUBLE => {
									},
									ENUM => {
									},
									FLOAT => {
									},
									INT => {
									},
									LONG => {
									},
									PERMITS => {
									},
									RECORD => {
									},
									SEALED => {
									},
									SHORT => {
									},
									STRICTFP => {
									},
									VOID => {
									},
									YIELD => {
									},
									REQUIRES => {
									},
									TO => {
									},
									WITH => {
									},
									OPEN => {
									},
									OPENS => {
									},
									USES => {
									},
									MODULE => {
									},
									EXPORTS => {
									},
									PROVIDES => {
									},
									TRANSITIVE => {
									},
									WHEN => {
									},
									IDENTIFIER => {
									},
									AT => {
									},
									LT => {
									},
									UNNAMED_PLACEHOLDER => {
										ret = self.method_declaration(modifiers)?;
									},
									_ => {
										self.jj_la1[43] = self.jj_gen;
										self.jj_consume_token(-1)?;
										return Err(ParseException::new());
									}
								}
							}
						}
					}
				},
				_ => {
					self.jj_la1[44] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.3
	/// <pre>{@code
	/// FieldDeclaration:
	/// {FieldModifier} UnannType VariableDeclaratorList ;
	/// VariableDeclaratorList:
	/// VariableDeclarator {, VariableDeclarator}
	/// VariableDeclarator:
	/// VariableDeclaratorId [= VariableInitializer]
	/// VariableDeclaratorId:
	/// Identifier [Dims]
	/// VariableInitializer:
	/// Expression
	/// ArrayInitializer
	/// }</pre>
	fn field_declaration(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::body::field_declaration::FieldDeclaration {
		let mut partial_type: Type;
		let variables: NodeList<VariableDeclarator> = NodeList<VariableDeclarator>::new();
		let mut val: VariableDeclarator;
		// Modifiers are already matched in the caller
		partial_type = self.r#type(&self.empty_node_list())?;
		val = self.variable_declarator(partial_type)?;
		variables.add(val);
		'label_16: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				COMMA => {
				},
				_ => {
					self.jj_la1[45] = self.jj_gen;
					break 'label_16;
				}
			}
			self.jj_consume_token(COMMA)?;
			val = self.variable_declarator(partial_type)?;
			variables.add(val);
		}
		self.jj_consume_token(SEMICOLON)?;
		let begin: JavaToken = self.or_if_invalid(modifier.begin, partial_type);
		{
			if "" != null {
				return FieldDeclaration::new(&self.range(begin, &self.token()), modifier.modifiers, modifier.annotations, variables);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.3
	/// <pre>{@code
	/// VariableDeclarator:
	/// VariableDeclaratorId [= VariableInitializer]
	/// VariableDeclaratorId:
	/// Identifier [Dims]
	/// VariableInitializer:
	/// Expression
	/// ArrayInitializer
	/// }</pre>
	fn variable_declarator(&mut self, partial_type: &crate::com::github::javaparser::ast::r#type::r#type::Type) -> crate::com::github::javaparser::ast::body::variable_declarator::VariableDeclarator {
		let mut id: Pair<SimpleName, List>;
		let mut init: Expression = null;
		id = self.variable_declarator_id()?;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			ASSIGN => {
				self.jj_consume_token(ASSIGN)?;
				init = self.variable_initializer()?;
			},
			_ => {
				self.jj_la1[46] = self.jj_gen;
				;
			}
		}
		{
			if "" != null {
				return VariableDeclarator::new(&self.range(id.a, &self.token()), &self.juggle_array_type(partial_type, id.b), id.a, init);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.3
	/// <pre>{@code
	/// VariableDeclaratorId:
	/// Identifier [Dims]
	/// }</pre>
	/// For convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-3.html#jls-Identifier
	/// <pre>{@code
	/// Identifier:
	/// IdentifierChars but not a Keyword or BooleanLiteral or NullLiteral
	/// IdentifierChars:
	/// JavaLetter {JavaLetterOrDigit}
	/// JavaLetter:
	/// any Unicode character that is a "Java letter"
	/// JavaLetterOrDigit:
	/// any Unicode character that is a "Java letter-or-digit"
	/// }</pre>
	/// For convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-Dims
	/// <pre>{@code
	/// Dims:
	/// {Annotation} [ ] {{Annotation} [ ]}
	/// }</pre>
	fn variable_declarator_id(&mut self) -> crate::com::github::javaparser::utils::pair::Pair {
		let mut name: SimpleName;
		let mut begin: JavaToken;
		let mut array_bracket_pair: ArrayBracketPair;
		let mut array_bracket_pairs: List = ArrayList::new(0);
		name = self.simple_name()?;
		begin = self.token();
		'label_17: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				LBRACKET => {
				},
				AT => {
				},
				_ => {
					self.jj_la1[47] = self.jj_gen;
					break 'label_17;
				}
			}
			array_bracket_pair = self.array_bracket_pair(Origin.NAME)?;
			array_bracket_pairs = self.add(array_bracket_pairs, array_bracket_pair);
		}
		if self.base.store_tokens {
			name.set_token_range(&name.get_token_range().get().with_end(&self.token())?);
		}
		{
			if "" != null {
				return Pair::new(name, array_bracket_pairs);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.3
	/// <pre>{@code
	/// VariableInitializer:
	/// Expression
	/// ArrayInitializer
	/// }</pre>
	fn variable_initializer(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			LBRACE => {
				ret = self.array_initializer()?;
			},
			ASSERT => {
			},
			BOOLEAN => {
			},
			BYTE => {
			},
			CHAR => {
			},
			DOUBLE => {
			},
			ENUM => {
			},
			FALSE => {
			},
			FLOAT => {
			},
			INT => {
			},
			LONG => {
			},
			NEW => {
			},
			NULL => {
			},
			PERMITS => {
			},
			RECORD => {
			},
			SEALED => {
			},
			SHORT => {
			},
			STRICTFP => {
			},
			SUPER => {
			},
			SWITCH => {
			},
			THIS => {
			},
			TRUE => {
			},
			VOID => {
			},
			YIELD => {
			},
			REQUIRES => {
			},
			TO => {
			},
			WITH => {
			},
			OPEN => {
			},
			OPENS => {
			},
			USES => {
			},
			MODULE => {
			},
			EXPORTS => {
			},
			PROVIDES => {
			},
			TRANSITIVE => {
			},
			WHEN => {
			},
			LONG_LITERAL => {
			},
			INTEGER_LITERAL => {
			},
			FLOATING_POINT_LITERAL => {
			},
			CHARACTER_LITERAL => {
			},
			STRING_LITERAL => {
			},
			TEXT_BLOCK_LITERAL => {
			},
			IDENTIFIER => {
			},
			LPAREN => {
			},
			AT => {
			},
			BANG => {
			},
			TILDE => {
			},
			INCR => {
			},
			DECR => {
			},
			PLUS => {
			},
			MINUS => {
			},
			UNNAMED_PLACEHOLDER => {
				ret = self.expression()?;
			},
			_ => {
				self.jj_la1[48] = self.jj_gen;
				self.jj_consume_token(-1)?;
				return Err(ParseException::new());
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// An array initializer is written as a comma-separated list of expressions, enclosed by braces { and }.
	/// A trailing comma may appear after the last expression in an array initializer and is ignored.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-10.html#jls-10.6
	/// <pre>{@code
	/// ArrayInitializer:
	/// { [VariableInitializerList] [,] }
	/// VariableInitializerList:
	/// VariableInitializer {, VariableInitializer}
	/// }</pre>
	/// <pre>{@code
	/// VariableInitializer:
	/// Expression
	/// ArrayInitializer
	/// }</pre>
	fn array_initializer(&mut self) -> crate::com::github::javaparser::ast::expr::array_initializer_expr::ArrayInitializerExpr {
		let mut values: NodeList<Expression> = self.empty_node_list();
		let mut val: Expression;
		let mut begin: JavaToken;
		self.jj_consume_token(LBRACE)?;
		begin = self.token();
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			ASSERT => {
			},
			BOOLEAN => {
			},
			BYTE => {
			},
			CHAR => {
			},
			DOUBLE => {
			},
			ENUM => {
			},
			FALSE => {
			},
			FLOAT => {
			},
			INT => {
			},
			LONG => {
			},
			NEW => {
			},
			NULL => {
			},
			PERMITS => {
			},
			RECORD => {
			},
			SEALED => {
			},
			SHORT => {
			},
			STRICTFP => {
			},
			SUPER => {
			},
			SWITCH => {
			},
			THIS => {
			},
			TRUE => {
			},
			VOID => {
			},
			YIELD => {
			},
			REQUIRES => {
			},
			TO => {
			},
			WITH => {
			},
			OPEN => {
			},
			OPENS => {
			},
			USES => {
			},
			MODULE => {
			},
			EXPORTS => {
			},
			PROVIDES => {
			},
			TRANSITIVE => {
			},
			WHEN => {
			},
			LONG_LITERAL => {
			},
			INTEGER_LITERAL => {
			},
			FLOATING_POINT_LITERAL => {
			},
			CHARACTER_LITERAL => {
			},
			STRING_LITERAL => {
			},
			TEXT_BLOCK_LITERAL => {
			},
			IDENTIFIER => {
			},
			LPAREN => {
			},
			LBRACE => {
			},
			AT => {
			},
			BANG => {
			},
			TILDE => {
			},
			INCR => {
			},
			DECR => {
			},
			PLUS => {
			},
			MINUS => {
			},
			UNNAMED_PLACEHOLDER => {
				val = self.variable_initializer()?;
				values = self.add(values, val);
				'label_18: while true {
					if self.jj_2_20(2) {} else {
						break 'label_18;
					}
					self.jj_consume_token(COMMA)?;
					val = self.variable_initializer()?;
					values = self.add(values, val);
				}
			},
			_ => {
				self.jj_la1[49] = self.jj_gen;
				;
			}
		}
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			COMMA => {
				self.jj_consume_token(COMMA)?;
			},
			_ => {
				self.jj_la1[50] = self.jj_gen;
				;
			}
		}
		self.jj_consume_token(RBRACE)?;
		{
			if "" != null {
				return ArrayInitializerExpr::new(&self.range(begin, &self.token()), values);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.4
	/// <pre>{@code
	/// MethodDeclaration:
	/// {MethodModifier} MethodHeader MethodBody
	/// MethodHeader:
	/// Result MethodDeclarator [Throws]
	/// TypeParameters {Annotation} Result MethodDeclarator [Throws]
	/// MethodDeclarator:
	/// Identifier ( [ReceiverParameter ,] [FormalParameterList] ) [Dims]
	/// ReceiverParameter:
	/// {Annotation} UnannType [Identifier .] this
	/// }</pre>
	fn method_declaration(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::body::method_declaration::MethodDeclaration {
		let mut type_parameters: RangedList<TypeParameter> = RangedList<TypeParameter>::new(&self.empty_node_list());
		let mut r#type: Type;
		let mut name: SimpleName;
		let mut parameters: Pair<NodeList<Parameter>, ReceiverParameter> = Pair<NodeList<Parameter>, ReceiverParameter>::new(&self.empty_node_list(), null);
		let mut array_bracket_pair: ArrayBracketPair;
		let mut array_bracket_pairs: List = ArrayList::new(0);
		let mut throws_: NodeList<ReferenceType> = self.empty_node_list();
		let mut body: BlockStmt = null;
		let mut annotations: NodeList<AnnotationExpr>;
		let mut begin: JavaToken = modifier.begin;
		let mut throw_type: ReferenceType;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			LT => {
				type_parameters = self.type_parameters()?;
				begin = self.or_if_invalid(begin, &type_parameters.range.get_begin());
			},
			_ => {
				self.jj_la1[51] = self.jj_gen;
				;
			}
		}
		annotations = self.annotations()?;
		modifier.annotations.add_all(annotations);
		begin = self.or_if_invalid(begin, &self.node_list_begin(annotations));
		r#type = self.result_type(&self.empty_node_list())?;
		begin = self.or_if_invalid(begin, r#type);
		name = self.simple_name()?;
		parameters = self.parameters()?;
		'label_19: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				LBRACKET => {
				},
				AT => {
				},
				_ => {
					self.jj_la1[52] = self.jj_gen;
					break 'label_19;
				}
			}
			array_bracket_pair = self.array_bracket_pair(Origin.NAME)?;
			array_bracket_pairs = self.add(array_bracket_pairs, array_bracket_pair);
		}
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			THROWS => {
				self.jj_consume_token(THROWS)?;
				throw_type = self.annotated_reference_type()?;
				throws_ = self.add(throws_, throw_type);
				'label_20: while true {
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						COMMA => {
						},
						_ => {
							self.jj_la1[53] = self.jj_gen;
							break 'label_20;
						}
					}
					self.jj_consume_token(COMMA)?;
					throw_type = self.annotated_reference_type()?;
					throws_ = self.add(throws_, throw_type);
				}
			},
			_ => {
				self.jj_la1[54] = self.jj_gen;
				;
			}
		}
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			LBRACE => {
				body = self.block()?;
			},
			SEMICOLON => {
				self.jj_consume_token(SEMICOLON)?;
			},
			_ => {
				self.jj_la1[55] = self.jj_gen;
				self.jj_consume_token(-1)?;
				return Err(ParseException::new());
			}
		}
		r#type = self.juggle_array_type(r#type, array_bracket_pairs);
		{
			if "" != null {
				return MethodDeclaration::new(&self.range(begin, &self.token()), modifier.modifiers, modifier.annotations, type_parameters.list, r#type, name, parameters.a, throws_, body, parameters.b);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	// TODO: JLS Has type and unannotated type, while JavaParser has type and annotated type.
	fn annotated_reference_type(&mut self) -> crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType {
		let mut annotations: NodeList<AnnotationExpr>;
		let mut r#type: ReferenceType;
		annotations = self.annotations()?;
		r#type = self.reference_type(annotations)?;
		{
			if "" != null {
				return r#type;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	// TODO: JLS Has type and unannotated type, while JavaParser has type and annotated type.
	fn annotated_type(&mut self) -> crate::com::github::javaparser::ast::r#type::r#type::Type {
		let mut annotations: NodeList<AnnotationExpr>;
		let mut r#type: Type;
		annotations = self.annotations()?;
		r#type = self.r#type(annotations)?;
		{
			if "" != null {
				return r#type;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// The JLS refers to parameters as {@code FormalParameter}.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.4.1
	/// <pre>{@code
	/// FormalParameterList:
	/// FormalParameter {, FormalParameter}
	/// FormalParameter:
	/// {VariableModifier} UnannType VariableDeclaratorId
	/// VariableArityParameter
	/// VariableArityParameter:
	/// {VariableModifier} UnannType {Annotation} ... Identifier
	/// VariableModifier:
	/// Annotation
	/// final
	/// }</pre>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.4
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-ReceiverParameter
	/// <pre>{@code
	/// MethodDeclarator:
	/// Identifier ( [ReceiverParameter ,] [FormalParameterList] ) [Dims]
	/// ReceiverParameter:
	/// {Annotation} UnannType [Identifier .] this
	/// }</pre>
	fn parameters(&mut self) -> crate::com::github::javaparser::utils::pair::Pair {
		let mut ret: NodeList<Parameter> = self.empty_node_list();
		let mut par: Parameter;
		let mut rp: ReceiverParameter = null;
		self.jj_consume_token(LPAREN)?;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			ABSTRACT => {
			},
			ASSERT => {
			},
			BOOLEAN => {
			},
			BYTE => {
			},
			CHAR => {
			},
			_DEFAULT => {
			},
			DOUBLE => {
			},
			ENUM => {
			},
			FINAL => {
			},
			FLOAT => {
			},
			INT => {
			},
			LONG => {
			},
			NATIVE => {
			},
			NON_SEALED => {
			},
			PERMITS => {
			},
			PRIVATE => {
			},
			PROTECTED => {
			},
			PUBLIC => {
			},
			RECORD => {
			},
			SEALED => {
			},
			SHORT => {
			},
			STATIC => {
			},
			STRICTFP => {
			},
			SYNCHRONIZED => {
			},
			TRANSIENT => {
			},
			VOLATILE => {
			},
			YIELD => {
			},
			REQUIRES => {
			},
			TO => {
			},
			WITH => {
			},
			OPEN => {
			},
			OPENS => {
			},
			USES => {
			},
			MODULE => {
			},
			EXPORTS => {
			},
			PROVIDES => {
			},
			TRANSITIVE => {
			},
			WHEN => {
			},
			IDENTIFIER => {
			},
			AT => {
			},
			UNNAMED_PLACEHOLDER => {
				if self.jj_2_21(2147483647) {
					rp = self.receiver_parameter()?;
				} else {
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						ABSTRACT => {
						},
						ASSERT => {
						},
						BOOLEAN => {
						},
						BYTE => {
						},
						CHAR => {
						},
						_DEFAULT => {
						},
						DOUBLE => {
						},
						ENUM => {
						},
						FINAL => {
						},
						FLOAT => {
						},
						INT => {
						},
						LONG => {
						},
						NATIVE => {
						},
						NON_SEALED => {
						},
						PERMITS => {
						},
						PRIVATE => {
						},
						PROTECTED => {
						},
						PUBLIC => {
						},
						RECORD => {
						},
						SEALED => {
						},
						SHORT => {
						},
						STATIC => {
						},
						STRICTFP => {
						},
						SYNCHRONIZED => {
						},
						TRANSIENT => {
						},
						VOLATILE => {
						},
						YIELD => {
						},
						REQUIRES => {
						},
						TO => {
						},
						WITH => {
						},
						OPEN => {
						},
						OPENS => {
						},
						USES => {
						},
						MODULE => {
						},
						EXPORTS => {
						},
						PROVIDES => {
						},
						TRANSITIVE => {
						},
						WHEN => {
						},
						IDENTIFIER => {
						},
						AT => {
						},
						UNNAMED_PLACEHOLDER => {
							par = self.parameter()?;
							ret = self.add(ret, par);
						},
						_ => {
							self.jj_la1[56] = self.jj_gen;
							self.jj_consume_token(-1)?;
							return Err(ParseException::new());
						}
					}
				}
				'label_21: while true {
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						COMMA => {
						},
						_ => {
							self.jj_la1[57] = self.jj_gen;
							break 'label_21;
						}
					}
					self.jj_consume_token(COMMA)?;
					par = self.parameter()?;
					ret = self.add(ret, par);
				}
			},
			_ => {
				self.jj_la1[58] = self.jj_gen;
				;
			}
		}
		self.jj_consume_token(RPAREN)?;
		{
			if "" != null {
				return Pair::new(ret, rp);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Note: Similar, but not identical to, {@code FormalParameter}.
	/// Note: Distinction between {@code LambdaParameters} and {@code InferredLambdaParameters} is presence of types.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.27.1
	/// <pre>{@code
	/// LambdaParameters:
	/// ( [LambdaParameterList] )
	/// Identifier
	/// LambdaParameterList:
	/// LambdaParameter {, LambdaParameter}
	/// Identifier {, Identifier}
	/// LambdaParameter:
	/// {VariableModifier} LambdaParameterType VariableDeclaratorId
	/// VariableArityParameter
	/// LambdaParameterType:
	/// UnannType
	/// var
	/// }</pre>
	/// For Convenience:
	/// <pre>{@code
	/// VariableArityParameter:
	/// {VariableModifier} UnannType {Annotation} ... Identifier
	/// VariableModifier:
	/// Annotation
	/// final
	/// VariableDeclaratorId:
	/// Identifier [Dims]
	/// Dims:
	/// {Annotation} [ ] {{Annotation} [ ]}
	/// }</pre>
	fn lambda_parameters(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let mut ret: NodeList<Parameter> = null;
		let mut par: Parameter;
		par = self.parameter()?;
		ret = self.add(ret, par);
		'label_22: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				COMMA => {
				},
				_ => {
					self.jj_la1[59] = self.jj_gen;
					break 'label_22;
				}
			}
			self.jj_consume_token(COMMA)?;
			par = self.parameter()?;
			ret = self.add(ret, par);
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Note: Similar, but not identical to, {@code FormalParameter}.
	/// Note: Distinction between {@code LambdaParameters} and {@code InferredLambdaParameters} is presence of types.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.27.1
	/// <pre>{@code
	/// LambdaParameters:
	/// ( [LambdaParameterList] )
	/// Identifier
	/// LambdaParameterList:
	/// LambdaParameter {, LambdaParameter}
	/// Identifier {, Identifier}
	/// LambdaParameter:
	/// {VariableModifier} LambdaParameterType VariableDeclaratorId
	/// VariableArityParameter
	/// LambdaParameterType:
	/// UnannType
	/// var
	/// }</pre>
	/// For Convenience:
	/// <pre>{@code
	/// VariableArityParameter:
	/// {VariableModifier} UnannType {Annotation} ... Identifier
	/// VariableModifier:
	/// Annotation
	/// final
	/// VariableDeclaratorId:
	/// Identifier [Dims]
	/// Dims:
	/// {Annotation} [ ] {{Annotation} [ ]}
	/// }</pre>
	fn inferred_lambda_parameters(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let mut ret: NodeList<Parameter> = null;
		let mut id: Pair<SimpleName, List>;
		id = self.variable_declarator_id()?;
		ret = self.add(ret, Parameter::new(&self.range(id.a, id.a), NodeList<Modifier>::new(), &self.empty_node_list(), UnknownType::new(), false, &self.empty_node_list(), id.a));
		'label_23: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				COMMA => {
				},
				_ => {
					self.jj_la1[60] = self.jj_gen;
					break 'label_23;
				}
			}
			self.jj_consume_token(COMMA)?;
			id = self.variable_declarator_id()?;
			ret = self.add(ret, Parameter::new(&self.range(id.a, id.a), NodeList<Modifier>::new(), &self.empty_node_list(), UnknownType::new(), false, &self.empty_node_list(), id.a));
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.4.1
	/// <pre>{@code
	/// FormalParameter:
	/// {VariableModifier} UnannType VariableDeclaratorId
	/// VariableArityParameter
	/// VariableArityParameter:
	/// {VariableModifier} UnannType {Annotation} ... Identifier
	/// VariableModifier:
	/// Annotation
	/// final
	/// }</pre>
	fn parameter(&mut self) -> crate::com::github::javaparser::ast::body::parameter::Parameter {
		let mut modifier: ModifierHolder;
		let mut partial_type: Type;
		let mut is_var_arg: bool = false;
		let mut id: Pair<SimpleName, List>;
		let mut var_arg_annotations: NodeList<AnnotationExpr> = self.empty_node_list();
		modifier = self.modifiers()?;
		partial_type = self.r#type(&self.empty_node_list())?;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			ELLIPSIS => {
			},
			AT => {
				var_arg_annotations = self.annotations()?;
				self.jj_consume_token(ELLIPSIS)?;
				is_var_arg = true;
			},
			_ => {
				self.jj_la1[61] = self.jj_gen;
				;
			}
		}
		id = self.variable_declarator_id()?;
		let begin: JavaToken = self.or_if_invalid(modifier.begin, partial_type);
		{
			if "" != null {
				return Parameter::new(&self.range(begin, &self.token()), modifier.modifiers, modifier.annotations, &self.juggle_array_type(partial_type, id.b), is_var_arg, var_arg_annotations, id.a);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.4
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-ReceiverParameter
	/// <pre>{@code
	/// MethodDeclarator:
	/// Identifier ( [ReceiverParameter ,] [FormalParameterList] ) [Dims]
	/// ReceiverParameter:
	/// {Annotation} UnannType [Identifier .] this
	/// }</pre>
	fn receiver_parameter(&mut self) -> crate::com::github::javaparser::ast::body::receiver_parameter::ReceiverParameter {
		let mut partial_type: Type;
		let mut id: Name;
		let mut annotations: NodeList<AnnotationExpr> = self.empty_node_list();
		annotations = self.annotations()?;
		partial_type = self.r#type(&self.empty_node_list())?;
		id = self.receiver_parameter_id()?;
		{
			if "" != null {
				return ReceiverParameter::new(&self.range(partial_type, &self.token()), annotations, partial_type, id);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.4
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-ReceiverParameter
	/// <pre>{@code
	/// MethodDeclarator:
	/// Identifier ( [ReceiverParameter ,] [FormalParameterList] ) [Dims]
	/// ReceiverParameter:
	/// {Annotation} UnannType [Identifier .] this
	/// }</pre>
	fn receiver_parameter_id(&mut self) -> crate::com::github::javaparser::ast::expr::name::Name {
		let mut ret: Name = null;
		if self.jj_2_22(2147483647) {
			ret = self.name()?;
			self.jj_consume_token(DOT)?;
		} else {
			;
		}
		self.jj_consume_token(THIS)?;
		{
			if "" != null {
				return Name::new(&self.token_range(), ret, self.token.image);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.8
	/// <pre>{@code
	/// ConstructorDeclaration:
	/// {ConstructorModifier} ConstructorDeclarator [Throws] ConstructorBody
	/// ConstructorDeclarator:
	/// [TypeParameters] SimpleTypeName ( [ReceiverParameter ,] [FormalParameterList] )
	/// SimpleTypeName:
	/// TypeIdentifier
	/// }</pre>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.8.7
	/// https://docs.oracle.com/javase/specs/jls/se25/html/jls-8.html#jls-ConstructorBody
	/// <pre>{@code
	/// ConstructorBody:
	/// { [BlockStatements] ConstructorInvocation [BlockStatements] }
	/// { [BlockStatements] }
	/// }</pre>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.8.7.1
	/// <pre>{@code
	/// ExplicitConstructorInvocation:
	/// [TypeArguments] this ( [ArgumentList] ) ;
	/// [TypeArguments] super ( [ArgumentList] ) ;
	/// ExpressionName . [TypeArguments] super ( [ArgumentList] ) ;
	/// Primary . [TypeArguments] super ( [ArgumentList] ) ;
	/// }</pre>
	fn constructor_declaration(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::body::constructor_declaration::ConstructorDeclaration {
		let mut type_parameters: RangedList<TypeParameter> = RangedList<TypeParameter>::new(&self.empty_node_list());
		let mut name: SimpleName;
		let mut parameters: Pair<NodeList<Parameter>, ReceiverParameter> = Pair<NodeList<Parameter>, ReceiverParameter>::new(&self.empty_node_list(), null);
		let mut throws_: NodeList<ReferenceType> = self.empty_node_list();
		let mut stmts: NodeList<Statement> = self.empty_node_list();
		let mut begin: JavaToken = modifier.begin;
		let mut block_begin: JavaToken = crate::com::github::javaparser::java_token::INVALID;
		let mut throw_type: ReferenceType;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			LT => {
				type_parameters = self.type_parameters()?;
				begin = self.or_if_invalid(begin, &type_parameters.range.get_begin());
			},
			_ => {
				self.jj_la1[62] = self.jj_gen;
				;
			}
		}
		// Modifiers matched in the caller
		name = self.simple_name()?;
		begin = self.or_if_invalid(begin, &type_parameters.range.get_begin());
		begin = self.or_if_invalid(begin, &self.token());
		parameters = self.parameters()?;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			THROWS => {
				self.jj_consume_token(THROWS)?;
				throw_type = self.annotated_reference_type()?;
				throws_ = self.add(throws_, throw_type);
				'label_24: while true {
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						COMMA => {
						},
						_ => {
							self.jj_la1[63] = self.jj_gen;
							break 'label_24;
						}
					}
					self.jj_consume_token(COMMA)?;
					throw_type = self.annotated_reference_type()?;
					throws_ = self.add(throws_, throw_type);
				}
			},
			_ => {
				self.jj_la1[64] = self.jj_gen;
				;
			}
		}
		self.jj_consume_token(LBRACE)?;
		block_begin = self.token();
		stmts = self.statements()?;
		self.jj_consume_token(RBRACE)?;
		{
			if "" != null {
				return ConstructorDeclaration::new(&self.range(begin, &self.token()), modifier.modifiers, modifier.annotations, type_parameters.list, name, parameters.a, throws_, BlockStmt::new(&self.range(block_begin, &self.token()), stmts), parameters.b);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.8.7.1
	/// <pre>{@code
	/// ExplicitConstructorInvocation:
	/// [TypeArguments] this ( [ArgumentList] ) ;
	/// [TypeArguments] super ( [ArgumentList] ) ;
	/// ExpressionName . [TypeArguments] super ( [ArgumentList] ) ;
	/// Primary . [TypeArguments] super ( [ArgumentList] ) ;
	/// }</pre>
	/// The same, but aligned on {@code super}, to emphasise how this grammar relates:
	/// <pre>{@code
	/// ExplicitConstructorInvocation:
	/// [TypeArguments] this ( [ArgumentList] ) ;
	/// [TypeArguments] super ( [ArgumentList] ) ;
	/// ExpressionName . [TypeArguments] super ( [ArgumentList] ) ;
	/// Primary . [TypeArguments] super ( [ArgumentList] ) ;
	/// }</pre>
	fn explicit_constructor_invocation(&mut self) -> crate::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt {
		let mut is_this: bool = false;
		let mut args: NodeList<Expression>;
		let mut expr: Expression = null;
		let mut type_args: RangedList<Type> = RangedList<Type>::new(null);
		let mut begin: JavaToken = crate::com::github::javaparser::java_token::INVALID;
		if self.jj_2_24(2147483647) {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				LT => {
					type_args = self.type_arguments()?;
					begin = type_args.range.get_begin();
				},
				_ => {
					self.jj_la1[65] = self.jj_gen;
					;
				}
			}
			self.jj_consume_token(THIS)?;
			begin = self.or_if_invalid(begin, &self.token());
			is_this = true;
			args = self.arguments()?;
			self.jj_consume_token(SEMICOLON)?;
		} else {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				ASSERT => {
				},
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				DOUBLE => {
				},
				ENUM => {
				},
				FALSE => {
				},
				FLOAT => {
				},
				INT => {
				},
				LONG => {
				},
				NEW => {
				},
				NULL => {
				},
				PERMITS => {
				},
				RECORD => {
				},
				SEALED => {
				},
				SHORT => {
				},
				STRICTFP => {
				},
				SUPER => {
				},
				THIS => {
				},
				TRUE => {
				},
				VOID => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				LONG_LITERAL => {
				},
				INTEGER_LITERAL => {
				},
				FLOATING_POINT_LITERAL => {
				},
				CHARACTER_LITERAL => {
				},
				STRING_LITERAL => {
				},
				TEXT_BLOCK_LITERAL => {
				},
				IDENTIFIER => {
				},
				LPAREN => {
				},
				AT => {
				},
				LT => {
				},
				UNNAMED_PLACEHOLDER => {
					if self.jj_2_23(2147483647) {
						expr = self.primary_expression_without_super_suffix()?;
						self.jj_consume_token(DOT)?;
						begin = self.or_if_invalid(begin, expr);
					} else {
						;
					}
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						LT => {
							type_args = self.type_arguments()?;
							begin = self.or_if_invalid(begin, &type_args.range.get_begin());
						},
						_ => {
							self.jj_la1[66] = self.jj_gen;
							;
						}
					}
					self.jj_consume_token(SUPER)?;
					begin = self.or_if_invalid(begin, &self.token());
					args = self.arguments()?;
					self.jj_consume_token(SEMICOLON)?;
				},
				_ => {
					self.jj_la1[67] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
		}
		{
			if "" != null {
				return ExplicitConstructorInvocationStmt::new(&self.range(begin, &self.token()), type_args.list, is_this, expr, args);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.5
	/// <pre>{@code
	/// Statement:
	/// StatementWithoutTrailingSubstatement
	/// LabeledStatement
	/// IfThenStatement
	/// IfThenElseStatement
	/// WhileStatement
	/// ForStatement
	/// StatementNoShortIf:
	/// StatementWithoutTrailingSubstatement
	/// LabeledStatementNoShortIf
	/// IfThenElseStatementNoShortIf
	/// WhileStatementNoShortIf
	/// ForStatementNoShortIf
	/// StatementWithoutTrailingSubstatement:
	/// Block
	/// EmptyStatement
	/// ExpressionStatement
	/// AssertStatement
	/// SwitchStatement
	/// DoStatement
	/// BreakStatement
	/// ContinueStatement
	/// ReturnStatement
	/// SynchronizedStatement
	/// ThrowStatement
	/// TryStatement
	/// YieldStatement
	/// }</pre>
	fn statements(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let mut ret: NodeList<Statement> = self.empty_node_list();
		let mut stmt: Statement;
		'label_25: while true {
			if self.jj_2_25(2) {} else {
				break 'label_25;
			}
			stmt = self.block_statement()?;
			ret = self.add(ret, stmt);
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.6
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.
	/// <pre>{@code
	/// InstanceInitializer:
	/// Block
	/// }</pre>
	/// <pre>{@code
	/// StaticInitializer:
	/// static Block
	/// }</pre>
	fn initializer_declaration(&mut self) -> crate::com::github::javaparser::ast::body::initializer_declaration::InitializerDeclaration {
		let mut body: BlockStmt;
		let mut begin: JavaToken = crate::com::github::javaparser::java_token::INVALID;
		let mut is_static: bool = false;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			STATIC => {
				self.jj_consume_token(STATIC)?;
				is_static = true;
				begin = self.token();
			},
			_ => {
				self.jj_la1[68] = self.jj_gen;
				;
			}
		}
		body = self.block()?;
		begin = self.or_if_invalid(begin, body);
		{
			if "" != null {
				return InitializerDeclaration::new(&self.range(begin, &self.token()), is_static, body);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/*
	 * Type, name and expression syntax follows.
	 */
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.1
	/// <pre>{@code
	/// Type:
	/// PrimitiveType
	/// ReferenceType
	/// }<pre>
	fn r#type(&mut self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::r#type::Type {
		let mut ret: Type;
		if self.jj_2_26(2147483647) {
			ret = self.reference_type(annotations)?;
		} else {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				DOUBLE => {
				},
				FLOAT => {
				},
				INT => {
				},
				LONG => {
				},
				SHORT => {
					ret = self.primitive_type(annotations)?;
				},
				_ => {
					self.jj_la1[69] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// // TODO: JLS Has type and unannotated type, while JavaParser has type and annotated type.
	/// Note that an array of primitives is considered a reference type.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.1
	/// <pre>{@code
	/// ReferenceType:
	/// ClassOrInterfaceType
	/// TypeVariable
	/// ArrayType
	/// ClassOrInterfaceType:
	/// ClassType
	/// InterfaceType
	/// ClassType:
	/// {Annotation} TypeIdentifier [TypeArguments]
	/// PackageName . {Annotation} TypeIdentifier [TypeArguments]
	/// ClassOrInterfaceType . {Annotation} TypeIdentifier [TypeArguments]
	/// InterfaceType:
	/// ClassType
	/// TypeVariable:
	/// {Annotation} TypeIdentifier
	/// ArrayType:
	/// PrimitiveType Dims
	/// ClassOrInterfaceType Dims
	/// TypeVariable Dims
	/// Dims:
	/// {Annotation} [ ] {{Annotation} [ ]}
	/// }<pre>
	fn reference_type(&mut self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::reference_type::ReferenceType {
		let mut r#type: Type;
		let mut array_bracket_pair: ArrayBracketPair;
		let mut array_bracket_pairs: List = ArrayList::new(0);
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			BOOLEAN => {
			},
			BYTE => {
			},
			CHAR => {
			},
			DOUBLE => {
			},
			FLOAT => {
			},
			INT => {
			},
			LONG => {
			},
			SHORT => {
				// Note that an array of primitives is considered a reference type.
				r#type = self.primitive_type(annotations)?;
				'label_26: while true {
					array_bracket_pair = self.array_bracket_pair(Origin.TYPE)?;
					array_bracket_pairs = self.add(array_bracket_pairs, array_bracket_pair);
					if self.jj_2_27(2147483647) {} else {
						break 'label_26;
					}
				}
			},
			ASSERT => {
			},
			ENUM => {
			},
			PERMITS => {
			},
			RECORD => {
			},
			SEALED => {
			},
			STRICTFP => {
			},
			YIELD => {
			},
			REQUIRES => {
			},
			TO => {
			},
			WITH => {
			},
			OPEN => {
			},
			OPENS => {
			},
			USES => {
			},
			MODULE => {
			},
			EXPORTS => {
			},
			PROVIDES => {
			},
			TRANSITIVE => {
			},
			WHEN => {
			},
			IDENTIFIER => {
			},
			UNNAMED_PLACEHOLDER => {
				r#type = self.class_or_interface_type(annotations)?;
				'label_27: while true {
					if self.jj_2_28(2147483647) {} else {
						break 'label_27;
					}
					array_bracket_pair = self.array_bracket_pair(Origin.TYPE)?;
					array_bracket_pairs = self.add(array_bracket_pairs, array_bracket_pair);
				}
			},
			_ => {
				self.jj_la1[70] = self.jj_gen;
				self.jj_consume_token(-1)?;
				return Err(ParseException::new());
			}
		}
		{
			if "" != null {
				return crate::com::github::javaparser::ast::r#type::array_type::ArrayType::wrap_in_array_types(r#type, array_bracket_pairs) as ReferenceType;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Array bracket pairs is referred to as {@code Dims} within the JLS.
	/// <pre>{@code
	/// Dims:
	/// {Annotation} [ ] {{Annotation} [ ]}
	/// }</pre>
	fn array_bracket_pair(&mut self, origin: &crate::com::github::javaparser::ast::r#type::array_type::Origin) -> crate::com::github::javaparser::ast::r#type::array_type::ArrayBracketPair {
		let mut annotations: NodeList<AnnotationExpr>;
		let mut begin: JavaToken = crate::com::github::javaparser::java_token::INVALID;
		annotations = self.annotations()?;
		self.jj_consume_token(LBRACKET)?;
		begin = self.or_if_invalid(begin, &self.token());
		self.jj_consume_token(RBRACKET)?;
		{
			if "" != null {
				return ArrayBracketPair::new(&self.range(begin, &self.token()), origin, annotations);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.9
	/// <blockquote>
	/// An intersection type takes the form T1 & ... & Tn (n > 0), where Ti (1 ≤ i ≤ n) are types.
	/// </blockquote>
	fn intersection_type(&mut self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::intersection_type::IntersectionType {
		let mut begin: JavaToken = crate::com::github::javaparser::java_token::INVALID;
		let mut element_type: ReferenceType;
		let mut elements: NodeList<ReferenceType> = self.empty_node_list();
		element_type = self.reference_type(annotations)?;
		begin = self.or_if_invalid(begin, element_type);
		elements = self.add(elements, element_type);
		self.jj_consume_token(BIT_AND)?;
		'label_28: while true {
			element_type = self.annotated_reference_type()?;
			elements = self.add(elements, element_type);
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				ASSERT => {
				},
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				DOUBLE => {
				},
				ENUM => {
				},
				FLOAT => {
				},
				INT => {
				},
				LONG => {
				},
				PERMITS => {
				},
				RECORD => {
				},
				SEALED => {
				},
				SHORT => {
				},
				STRICTFP => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				IDENTIFIER => {
				},
				AT => {
				},
				UNNAMED_PLACEHOLDER => {
				},
				_ => {
					self.jj_la1[71] = self.jj_gen;
					break 'label_28;
				}
			}
		}
		{
			if "" != null {
				return IntersectionType::new(&self.range(begin, &self.token()), elements);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	// TODO: JLS Has type and unannotated type, while JavaParser has type and annotated type.
	fn annotated_class_or_interface_type(&mut self) -> crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType {
		let mut annotations: NodeList<AnnotationExpr> = NodeList<AnnotationExpr>::new();
		let mut cit: ClassOrInterfaceType;
		annotations = self.annotations()?;
		cit = self.class_or_interface_type(annotations)?;
		{
			if "" != null {
				return cit;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	// TODO: JLS Has type and unannotated type, while JavaParser has type and annotated type.
	fn class_or_interface_type(&mut self, first_annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType {
		let mut ret: ClassOrInterfaceType;
		let mut name: SimpleName;
		let mut type_args: RangedList<Type> = RangedList<Type>::new(null);
		let mut begin: JavaToken;
		let mut annotations: NodeList<AnnotationExpr> = NodeList<AnnotationExpr>::new();
		name = self.simple_name()?;
		begin = self.token();
		if self.jj_2_29(2) {
			type_args = self.type_arguments()?;
		} else {
			;
		}
		ret = ClassOrInterfaceType::new(&self.range(begin, &self.token()), null, name, type_args.list, first_annotations);
		type_args = RangedList<Type>::new(null);
		'label_29: while true {
			if self.jj_2_30(2) {} else {
				break 'label_29;
			}
			self.jj_consume_token(DOT)?;
			annotations = self.annotations()?;
			name = self.simple_name()?;
			if self.jj_2_31(2) {
				type_args = self.type_arguments()?;
			} else {
				;
			}
			ret = ClassOrInterfaceType::new(&self.range(begin, &self.token()), ret, name, type_args.list, annotations);
			type_args = RangedList<Type>::new(null);
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.5.1
	/// <pre>{@code
	/// TypeArguments:
	/// < TypeArgumentList >
	/// TypeArgumentList:
	/// TypeArgument {, TypeArgument}
	/// TypeArgument:
	/// ReferenceType
	/// Wildcard
	/// }<pre>
	fn type_arguments(&mut self) -> crate::com::github::javaparser::ranged_list::RangedList {
		let ret: RangedList<Type> = RangedList<Type>::new(NodeList<Type>::new());
		let mut r#type: Type;
		self.jj_consume_token(LT)?;
		ret.begin_at(&self.token());
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			ASSERT => {
			},
			BOOLEAN => {
			},
			BYTE => {
			},
			CHAR => {
			},
			DOUBLE => {
			},
			ENUM => {
			},
			FLOAT => {
			},
			INT => {
			},
			LONG => {
			},
			PERMITS => {
			},
			RECORD => {
			},
			SEALED => {
			},
			SHORT => {
			},
			STRICTFP => {
			},
			YIELD => {
			},
			REQUIRES => {
			},
			TO => {
			},
			WITH => {
			},
			OPEN => {
			},
			OPENS => {
			},
			USES => {
			},
			MODULE => {
			},
			EXPORTS => {
			},
			PROVIDES => {
			},
			TRANSITIVE => {
			},
			WHEN => {
			},
			IDENTIFIER => {
			},
			AT => {
			},
			HOOK => {
			},
			UNNAMED_PLACEHOLDER => {
				r#type = self.type_argument()?;
				ret.add(r#type);
				'label_30: while true {
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						COMMA => {
						},
						_ => {
							self.jj_la1[72] = self.jj_gen;
							break 'label_30;
						}
					}
					self.jj_consume_token(COMMA)?;
					r#type = self.type_argument()?;
					ret.add(r#type);
				}
			},
			_ => {
				self.jj_la1[73] = self.jj_gen;
				;
			}
		}
		self.jj_consume_token(GT)?;
		ret.end_at(&self.token());
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.5.1
	/// <pre>{@code
	/// TypeArguments:
	/// < TypeArgumentList >
	/// TypeArgumentList:
	/// TypeArgument {, TypeArgument}
	/// TypeArgument:
	/// ReferenceType
	/// Wildcard
	/// }<pre>
	fn type_argument(&mut self) -> crate::com::github::javaparser::ast::r#type::r#type::Type {
		let mut ret: Type;
		let mut annotations: NodeList<AnnotationExpr>;
		annotations = self.annotations()?;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			ASSERT => {
			},
			BOOLEAN => {
			},
			BYTE => {
			},
			CHAR => {
			},
			DOUBLE => {
			},
			ENUM => {
			},
			FLOAT => {
			},
			INT => {
			},
			LONG => {
			},
			PERMITS => {
			},
			RECORD => {
			},
			SEALED => {
			},
			SHORT => {
			},
			STRICTFP => {
			},
			YIELD => {
			},
			REQUIRES => {
			},
			TO => {
			},
			WITH => {
			},
			OPEN => {
			},
			OPENS => {
			},
			USES => {
			},
			MODULE => {
			},
			EXPORTS => {
			},
			PROVIDES => {
			},
			TRANSITIVE => {
			},
			WHEN => {
			},
			IDENTIFIER => {
			},
			UNNAMED_PLACEHOLDER => {
				ret = self.r#type(annotations)?;
			},
			HOOK => {
				ret = self.wildcard(annotations)?;
			},
			_ => {
				self.jj_la1[74] = self.jj_gen;
				self.jj_consume_token(-1)?;
				return Err(ParseException::new());
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.5.1
	/// <pre>{@code
	/// Wildcard:
	/// {Annotation} ? [WildcardBounds]
	/// WildcardBounds:
	/// extends ReferenceType
	/// super ReferenceType
	/// }<pre>
	fn wildcard(&mut self, first_annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::wildcard_type::WildcardType {
		let mut ext: ReferenceType = null;
		let mut sup: ReferenceType = null;
		let mut begin: JavaToken;
		let mut annotations: NodeList<AnnotationExpr> = NodeList<AnnotationExpr>::new();
		self.jj_consume_token(HOOK)?;
		begin = self.token();
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			EXTENDS => {
			},
			SUPER => {
				match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
					EXTENDS => {
						self.jj_consume_token(EXTENDS)?;
						annotations = self.annotations()?;
						ext = self.reference_type(annotations)?;
					},
					SUPER => {
						self.jj_consume_token(SUPER)?;
						annotations = self.annotations()?;
						sup = self.reference_type(annotations)?;
					},
					_ => {
						self.jj_la1[75] = self.jj_gen;
						self.jj_consume_token(-1)?;
						return Err(ParseException::new());
					}
				}
			},
			_ => {
				self.jj_la1[76] = self.jj_gen;
				;
			}
		}
		{
			if "" != null {
				return WildcardType::new(&self.range(begin, &self.token()), ext, sup, first_annotations);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Note that {@code char} and {@code byte} are treated as an {@code IntegralType}, which is a subtype of {@code NumericType}.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-4.html#jls-4.2
	/// <pre>{@code
	/// PrimitiveType:
	/// {Annotation} NumericType
	/// {Annotation} boolean
	/// NumericType:
	/// IntegralType
	/// FloatingPointType
	/// IntegralType:
	/// (one of)
	/// byte short int long char
	/// FloatingPointType:
	/// (one of)
	/// float double
	/// }<pre>
	fn primitive_type(&mut self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::primitive_type::PrimitiveType {
		let mut ret: PrimitiveType;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			BOOLEAN => {
				self.jj_consume_token(BOOLEAN)?;
				ret = PrimitiveType::new(&self.token_range(), crate::com::github::javaparser::ast::r#type::primitive_type::Primitive::Boolean, annotations);
			},
			CHAR => {
				self.jj_consume_token(CHAR)?;
				ret = PrimitiveType::new(&self.token_range(), crate::com::github::javaparser::ast::r#type::primitive_type::Primitive::Char, annotations);
			},
			BYTE => {
				self.jj_consume_token(BYTE)?;
				ret = PrimitiveType::new(&self.token_range(), crate::com::github::javaparser::ast::r#type::primitive_type::Primitive::Byte, annotations);
			},
			SHORT => {
				self.jj_consume_token(SHORT)?;
				ret = PrimitiveType::new(&self.token_range(), crate::com::github::javaparser::ast::r#type::primitive_type::Primitive::Short, annotations);
			},
			INT => {
				self.jj_consume_token(INT)?;
				ret = PrimitiveType::new(&self.token_range(), crate::com::github::javaparser::ast::r#type::primitive_type::Primitive::Int, annotations);
			},
			LONG => {
				self.jj_consume_token(LONG)?;
				ret = PrimitiveType::new(&self.token_range(), crate::com::github::javaparser::ast::r#type::primitive_type::Primitive::Long, annotations);
			},
			FLOAT => {
				self.jj_consume_token(FLOAT)?;
				ret = PrimitiveType::new(&self.token_range(), crate::com::github::javaparser::ast::r#type::primitive_type::Primitive::Float, annotations);
			},
			DOUBLE => {
				self.jj_consume_token(DOUBLE)?;
				ret = PrimitiveType::new(&self.token_range(), crate::com::github::javaparser::ast::r#type::primitive_type::Primitive::Double, annotations);
			},
			_ => {
				self.jj_la1[77] = self.jj_gen;
				self.jj_consume_token(-1)?;
				return Err(ParseException::new());
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.4.5
	/// <pre>{@code
	/// Result:
	/// UnannType
	/// void
	/// }<pre>
	fn result_type(&mut self, annotations: &crate::com::github::javaparser::ast::node_list::NodeList) -> crate::com::github::javaparser::ast::r#type::r#type::Type {
		let mut ret: Type;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			VOID => {
				self.jj_consume_token(VOID)?;
				ret = VoidType::new(&self.token_range());
			},
			ASSERT => {
			},
			BOOLEAN => {
			},
			BYTE => {
			},
			CHAR => {
			},
			DOUBLE => {
			},
			ENUM => {
			},
			FLOAT => {
			},
			INT => {
			},
			LONG => {
			},
			PERMITS => {
			},
			RECORD => {
			},
			SEALED => {
			},
			SHORT => {
			},
			STRICTFP => {
			},
			YIELD => {
			},
			REQUIRES => {
			},
			TO => {
			},
			WITH => {
			},
			OPEN => {
			},
			OPENS => {
			},
			USES => {
			},
			MODULE => {
			},
			EXPORTS => {
			},
			PROVIDES => {
			},
			TRANSITIVE => {
			},
			WHEN => {
			},
			IDENTIFIER => {
			},
			UNNAMED_PLACEHOLDER => {
				ret = self.r#type(annotations)?;
			},
			_ => {
				self.jj_la1[78] = self.jj_gen;
				self.jj_consume_token(-1)?;
				return Err(ParseException::new());
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// A {@code SimpleName} is just an identifier.
	/// A {@code Name} can be a {@code SimpleName} or a {@code SimpleName} with qualifiers (e.g. a class or object reference).
	/// Note that no disambiguation is made as to exactly what type of name it is - e.g. whether it is a package, subclass, or field. That happens within JavaParser, rather than the grammar.
	fn name(&mut self) -> crate::com::github::javaparser::ast::expr::name::Name {
		let mut ret: Name;
		self.identifier()?;
		ret = Name::new(&self.token_range(), null, self.token.image);
		'label_31: while true {
			if self.jj_2_32(2) {} else {
				break 'label_31;
			}
			self.jj_consume_token(DOT)?;
			self.identifier()?;
			ret = Name::new(&self.range(ret, &self.token()), ret, self.token.image);
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// A {@code SimpleName} is just an identifier.
	/// A {@code Name} can be a {@code SimpleName} or a {@code SimpleName} with qualifiers (e.g. a class or object reference).
	/// Note that no disambiguation is made as to exactly what type of name it is - e.g. whether it is a package, subclass, or field. That happens within JavaParser, rather than the grammar.
	fn simple_name(&mut self) -> crate::com::github::javaparser::ast::expr::simple_name::SimpleName {
		let mut ret: SimpleName;
		self.identifier()?;
		ret = SimpleName::new(&self.token_range(), self.token.image);
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-3.html#jls-3.8
	/// <pre>{@code
	/// Identifier:
	/// IdentifierChars but not a Keyword or BooleanLiteral or NullLiteral
	/// IdentifierChars:
	/// JavaLetter {JavaLetterOrDigit}
	/// JavaLetter:
	/// any Unicode character that is a "Java letter"
	/// }</pre>
	/// For Convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-3.html#jls-3.9
	/// <blockquote>
	/// 51 character sequences, formed from ASCII letters, are reserved for use as keywords and cannot be used as identifiers (§3.8).
	/// </blockquote>
	/// <pre>{@code
	/// Keyword:
	/// (one of)
	/// abstract   continue   for          new         switch
	/// assert     default    if           package     synchronized
	/// boolean    do         goto         private     this
	/// break      double     implements   protected   throw
	/// byte       else       import       public      throws
	/// case       enum       instanceof   return      transient
	/// catch      extends    int          short       try
	/// char       final      interface    static      void
	/// class      finally    long         strictfp    volatile
	/// const      float      native       super       while
	/// _ (underscore)
	/// }</pre>
	fn identifier(&mut self) -> java::lang::String {
		let mut ret: String;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			MODULE => {
				self.jj_consume_token(MODULE)?;
			},
			REQUIRES => {
				self.jj_consume_token(REQUIRES)?;
			},
			TO => {
				self.jj_consume_token(TO)?;
			},
			WITH => {
				self.jj_consume_token(WITH)?;
			},
			OPEN => {
				self.jj_consume_token(OPEN)?;
			},
			OPENS => {
				self.jj_consume_token(OPENS)?;
			},
			USES => {
				self.jj_consume_token(USES)?;
			},
			EXPORTS => {
				self.jj_consume_token(EXPORTS)?;
			},
			PROVIDES => {
				self.jj_consume_token(PROVIDES)?;
			},
			TRANSITIVE => {
				self.jj_consume_token(TRANSITIVE)?;
			},
			ENUM => {
				self.jj_consume_token(ENUM)?;
			},
			STRICTFP => {
				self.jj_consume_token(STRICTFP)?;
			},
			YIELD => {
				self.jj_consume_token(YIELD)?;
			},
			RECORD => {
				self.jj_consume_token(RECORD)?;
			},
			PERMITS => {
				self.jj_consume_token(PERMITS)?;
			},
			SEALED => {
				self.jj_consume_token(SEALED)?;
			},
			WHEN => {
				self.jj_consume_token(WHEN)?;
			},
			UNNAMED_PLACEHOLDER => {
				self.jj_consume_token(UNNAMED_PLACEHOLDER)?;
			},
			ASSERT => {
				self.jj_consume_token(ASSERT)?;
			},
			IDENTIFIER => {
				self.jj_consume_token(IDENTIFIER)?;
			},
			_ => {
				self.jj_la1[79] = self.jj_gen;
				self.jj_consume_token(-1)?;
				return Err(ParseException::new());
			}
		}
		ret = self.token.image;
		self.set_token_kind(IDENTIFIER);
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/*
	 * Expression syntax follows.
	 */
	fn expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		let mut op: Operator;
		let mut value: Expression;
		let mut lambda_body: Statement = null;
		let mut type_args: RangedList<Type> = RangedList<Type>::new(null);
		ret = self.conditional_expression()?;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			DOUBLECOLON => {
			},
			ASSIGN => {
			},
			ARROW => {
			},
			PLUSASSIGN => {
			},
			MINUSASSIGN => {
			},
			STARASSIGN => {
			},
			SLASHASSIGN => {
			},
			ANDASSIGN => {
			},
			ORASSIGN => {
			},
			XORASSIGN => {
			},
			REMASSIGN => {
			},
			LSHIFTASSIGN => {
			},
			RSIGNEDSHIFTASSIGN => {
			},
			RUNSIGNEDSHIFTASSIGN => {
				if self.jj_2_33(2) {
					op = self.assignment_operator()?;
					value = self.expression()?;
					ret = AssignExpr::new(&self.range(ret, &self.token()), ret, value, op);
				} else {
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						ARROW => {
							self.jj_consume_token(ARROW)?;
							lambda_body = self.lambda_body()?;
							ret = self.generate_lambda(ret, lambda_body);
						},
						DOUBLECOLON => {
							self.jj_consume_token(DOUBLECOLON)?;
							match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
								LT => {
									type_args = self.type_arguments()?;
								},
								_ => {
									self.jj_la1[80] = self.jj_gen;
									;
								}
							}
							match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
								ASSERT => {
								},
								ENUM => {
								},
								PERMITS => {
								},
								RECORD => {
								},
								SEALED => {
								},
								STRICTFP => {
								},
								YIELD => {
								},
								REQUIRES => {
								},
								TO => {
								},
								WITH => {
								},
								OPEN => {
								},
								OPENS => {
								},
								USES => {
								},
								MODULE => {
								},
								EXPORTS => {
								},
								PROVIDES => {
								},
								TRANSITIVE => {
								},
								WHEN => {
								},
								IDENTIFIER => {
								},
								UNNAMED_PLACEHOLDER => {
									self.identifier()?;
								},
								NEW => {
									self.jj_consume_token(NEW)?;
								},
								_ => {
									self.jj_la1[81] = self.jj_gen;
									self.jj_consume_token(-1)?;
									return Err(ParseException::new());
								}
							}
							ret = MethodReferenceExpr::new(&self.range(ret, &self.token()), ret, type_args.list, self.token.image);
						},
						_ => {
							self.jj_la1[82] = self.jj_gen;
							self.jj_consume_token(-1)?;
							return Err(ParseException::new());
						}
					}
				}
			},
			_ => {
				self.jj_la1[83] = self.jj_gen;
				;
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.26
	/// <pre>{@code
	/// AssignmentExpression:
	/// ConditionalExpression
	/// Assignment
	/// Assignment:
	/// LeftHandSide AssignmentOperator Expression
	/// LeftHandSide:
	/// ExpressionName
	/// FieldAccess
	/// ArrayAccess
	/// AssignmentOperator:
	/// (one of)
	/// =  *=  /=  %=  +=  -=  <<=  >>=  >>>=  &=  ^=  |=
	/// }<pre>
	fn assignment_operator(&mut self) -> crate::com::github::javaparser::ast::expr::assign_expr::Operator {
		let mut ret: Operator;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			ASSIGN => {
				self.jj_consume_token(ASSIGN)?;
				ret = crate::com::github::javaparser::ast::expr::assign_expr::Operator::Assign;
			},
			STARASSIGN => {
				self.jj_consume_token(STARASSIGN)?;
				ret = crate::com::github::javaparser::ast::expr::assign_expr::Operator::Multiply;
			},
			SLASHASSIGN => {
				self.jj_consume_token(SLASHASSIGN)?;
				ret = crate::com::github::javaparser::ast::expr::assign_expr::Operator::Divide;
			},
			REMASSIGN => {
				self.jj_consume_token(REMASSIGN)?;
				ret = crate::com::github::javaparser::ast::expr::assign_expr::Operator::Remainder;
			},
			PLUSASSIGN => {
				self.jj_consume_token(PLUSASSIGN)?;
				ret = crate::com::github::javaparser::ast::expr::assign_expr::Operator::Plus;
			},
			MINUSASSIGN => {
				self.jj_consume_token(MINUSASSIGN)?;
				ret = crate::com::github::javaparser::ast::expr::assign_expr::Operator::Minus;
			},
			LSHIFTASSIGN => {
				self.jj_consume_token(LSHIFTASSIGN)?;
				ret = crate::com::github::javaparser::ast::expr::assign_expr::Operator::LeftShift;
			},
			RSIGNEDSHIFTASSIGN => {
				self.jj_consume_token(RSIGNEDSHIFTASSIGN)?;
				ret = crate::com::github::javaparser::ast::expr::assign_expr::Operator::SignedRightShift;
			},
			RUNSIGNEDSHIFTASSIGN => {
				self.jj_consume_token(RUNSIGNEDSHIFTASSIGN)?;
				ret = crate::com::github::javaparser::ast::expr::assign_expr::Operator::UnsignedRightShift;
			},
			ANDASSIGN => {
				self.jj_consume_token(ANDASSIGN)?;
				ret = crate::com::github::javaparser::ast::expr::assign_expr::Operator::BinaryAnd;
			},
			XORASSIGN => {
				self.jj_consume_token(XORASSIGN)?;
				ret = crate::com::github::javaparser::ast::expr::assign_expr::Operator::Xor;
			},
			ORASSIGN => {
				self.jj_consume_token(ORASSIGN)?;
				ret = crate::com::github::javaparser::ast::expr::assign_expr::Operator::BinaryOr;
			},
			_ => {
				self.jj_la1[84] = self.jj_gen;
				self.jj_consume_token(-1)?;
				return Err(ParseException::new());
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// // TODO: Examine further re: missing(?) {@code LambdaExpression} or whether it is permissive enough to include it.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.25
	/// <pre>{@code
	/// ConditionalExpression:
	/// ConditionalOrExpression
	/// ConditionalOrExpression ? Expression : ConditionalExpression
	/// ConditionalOrExpression ? Expression : LambdaExpression
	/// }<pre>
	fn conditional_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		let mut left: Expression;
		let mut right: Expression;
		ret = self.conditional_or_expression()?;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			HOOK => {
				self.jj_consume_token(HOOK)?;
				left = self.expression()?;
				self.jj_consume_token(COLON)?;
				right = self.expression()?;
				ret = ConditionalExpr::new(&self.range(ret, &self.token()), ret, left, right);
			},
			_ => {
				self.jj_la1[85] = self.jj_gen;
				;
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// <strong>
	/// Note subtle distinctions between inclusive and exclusive expressions.
	/// </strong>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.24
	/// <pre>{@code
	/// ConditionalOrExpression:
	/// ConditionalAndExpression
	/// ConditionalOrExpression || ConditionalAndExpression
	/// }<pre>
	fn conditional_or_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		let mut right: Expression;
		// First consider a higher-precedence operator, before considering the token as the left-hand part of this expression.
		ret = self.conditional_and_expression()?;
		'label_32: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				SC_OR => {
				},
				_ => {
					self.jj_la1[86] = self.jj_gen;
					break 'label_32;
				}
			}
			self.jj_consume_token(SC_OR)?;
			right = self.conditional_and_expression()?;
			ret = BinaryExpr::new(&self.range(ret, &self.token()), ret, right, crate::com::github::javaparser::ast::expr::binary_expr::Operator::Or);
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// <strong>
	/// Note subtle distinctions between inclusive and exclusive expressions.
	/// </strong>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.23
	/// <pre>{@code
	/// ConditionalAndExpression:
	/// InclusiveOrExpression
	/// ConditionalAndExpression && InclusiveOrExpression
	/// }<pre>
	/// For Convenience:
	/// <pre>{@code
	/// AndExpression:
	/// EqualityExpression
	/// AndExpression & EqualityExpression
	/// ExclusiveOrExpression:
	/// AndExpression
	/// ExclusiveOrExpression ^ AndExpression
	/// InclusiveOrExpression:
	/// ExclusiveOrExpression
	/// InclusiveOrExpression | ExclusiveOrExpression
	/// }<pre>
	fn conditional_and_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		let mut right: Expression;
		// First consider a higher-precedence operator, before considering the token as the left-hand part of this expression.
		ret = self.inclusive_or_expression()?;
		'label_33: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				SC_AND => {
				},
				_ => {
					self.jj_la1[87] = self.jj_gen;
					break 'label_33;
				}
			}
			self.jj_consume_token(SC_AND)?;
			right = self.inclusive_or_expression()?;
			ret = BinaryExpr::new(&self.range(ret, &self.token()), ret, right, crate::com::github::javaparser::ast::expr::binary_expr::Operator::And);
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// <strong>
	/// Note subtle distinctions between inclusive and exclusive expressions.
	/// </strong>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.22
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-InclusiveOrExpression
	/// <pre>{@code
	/// AndExpression:
	/// EqualityExpression
	/// AndExpression & EqualityExpression
	/// ExclusiveOrExpression:
	/// AndExpression
	/// ExclusiveOrExpression ^ AndExpression
	/// InclusiveOrExpression:
	/// ExclusiveOrExpression
	/// InclusiveOrExpression | ExclusiveOrExpression
	/// }<pre>
	fn inclusive_or_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		let mut right: Expression;
		// First consider a higher-precedence operator, before considering the token as the left-hand part of this expression.
		ret = self.exclusive_or_expression()?;
		'label_34: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				BIT_OR => {
				},
				_ => {
					self.jj_la1[88] = self.jj_gen;
					break 'label_34;
				}
			}
			self.jj_consume_token(BIT_OR)?;
			right = self.exclusive_or_expression()?;
			ret = BinaryExpr::new(&self.range(ret, &self.token()), ret, right, crate::com::github::javaparser::ast::expr::binary_expr::Operator::BinaryOr);
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// <strong>
	/// Note subtle distinctions between inclusive and exclusive expressions.
	/// </strong>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.22
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-ExclusiveOrExpression
	/// <pre>{@code
	/// AndExpression:
	/// EqualityExpression
	/// AndExpression & EqualityExpression
	/// ExclusiveOrExpression:
	/// AndExpression
	/// ExclusiveOrExpression ^ AndExpression
	/// InclusiveOrExpression:
	/// ExclusiveOrExpression
	/// InclusiveOrExpression | ExclusiveOrExpression
	/// }<pre>
	fn exclusive_or_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		let mut right: Expression;
		// First consider a higher-precedence operator, before considering the token as the left-hand part of this expression.
		ret = self.and_expression()?;
		'label_35: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				XOR => {
				},
				_ => {
					self.jj_la1[89] = self.jj_gen;
					break 'label_35;
				}
			}
			self.jj_consume_token(XOR)?;
			right = self.and_expression()?;
			ret = BinaryExpr::new(&self.range(ret, &self.token()), ret, right, crate::com::github::javaparser::ast::expr::binary_expr::Operator::Xor);
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// <strong>
	/// Note subtle distinctions between inclusive and exclusive expressions.
	/// </strong>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.22
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-AndExpression
	/// <pre>{@code
	/// AndExpression:
	/// EqualityExpression
	/// AndExpression & EqualityExpression
	/// ExclusiveOrExpression:
	/// AndExpression
	/// ExclusiveOrExpression ^ AndExpression
	/// InclusiveOrExpression:
	/// ExclusiveOrExpression
	/// InclusiveOrExpression | ExclusiveOrExpression
	/// }<pre>
	fn and_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		let mut right: Expression;
		// First consider a higher-precedence operator, before considering the token as the left-hand part of this expression.
		ret = self.equality_expression()?;
		'label_36: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				BIT_AND => {
				},
				_ => {
					self.jj_la1[90] = self.jj_gen;
					break 'label_36;
				}
			}
			self.jj_consume_token(BIT_AND)?;
			right = self.equality_expression()?;
			ret = BinaryExpr::new(&self.range(ret, &self.token()), ret, right, crate::com::github::javaparser::ast::expr::binary_expr::Operator::BinaryAnd);
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// // Note that instanceof is a {@code RelationalExpression} within the JLS, which differs from JavaParser
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.21
	/// <pre>{@code
	/// EqualityExpression:
	/// RelationalExpression
	/// EqualityExpression == RelationalExpression
	/// EqualityExpression != RelationalExpression
	/// }<pre>
	/// For Convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.20
	/// <pre>{@code
	/// RelationalExpression:
	/// ShiftExpression
	/// RelationalExpression < ShiftExpression
	/// RelationalExpression > ShiftExpression
	/// RelationalExpression <= ShiftExpression
	/// RelationalExpression >= ShiftExpression
	/// RelationalExpression instanceof ReferenceType
	/// }<pre>
	fn equality_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		let mut right: Expression;
		let mut op: Operator;
		// First consider a higher-precedence operator, before considering the token as the left-hand part of this expression.
		// Note that instanceof is a {@code RelationalExpression} within the JLS, which differs from JavaParser
		ret = self.instance_of_expression()?;
		'label_37: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				EQ => {
				},
				NE => {
				},
				_ => {
					self.jj_la1[91] = self.jj_gen;
					break 'label_37;
				}
			}
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				EQ => {
					self.jj_consume_token(EQ)?;
					op = crate::com::github::javaparser::ast::expr::binary_expr::Operator::Equals;
				},
				NE => {
					self.jj_consume_token(NE)?;
					op = crate::com::github::javaparser::ast::expr::binary_expr::Operator::NotEquals;
				},
				_ => {
					self.jj_la1[92] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
			right = self.instance_of_expression()?;
			ret = BinaryExpr::new(&self.range(ret, &self.token()), ret, right, op);
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se25/html/jls-14.html#jls-14.30
	/// <pre>{@code
	/// Pattern:
	/// TypePattern
	/// RecordPattern
	/// }<pre>
	fn pattern_expression(&mut self) -> crate::com::github::javaparser::ast::expr::pattern_expr::PatternExpr {
		let mut ret: PatternExpr;
		if self.jj_2_34(2147483647) {
			ret = self.type_pattern_expression()?;
		} else {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				ABSTRACT => {
				},
				ASSERT => {
				},
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				_DEFAULT => {
				},
				DOUBLE => {
				},
				ENUM => {
				},
				FINAL => {
				},
				FLOAT => {
				},
				INT => {
				},
				LONG => {
				},
				NATIVE => {
				},
				NON_SEALED => {
				},
				PERMITS => {
				},
				PRIVATE => {
				},
				PROTECTED => {
				},
				PUBLIC => {
				},
				RECORD => {
				},
				SEALED => {
				},
				SHORT => {
				},
				STATIC => {
				},
				STRICTFP => {
				},
				SYNCHRONIZED => {
				},
				TRANSIENT => {
				},
				VOLATILE => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				IDENTIFIER => {
				},
				AT => {
				},
				UNNAMED_PLACEHOLDER => {
					ret = self.record_pattern_expression()?;
				},
				_ => {
					self.jj_la1[93] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se25/html/jls-14.html#jls-14.30
	/// https://openjdk.org/jeps/456
	/// <pre>{@code
	/// ComponentPattern:
	/// Pattern
	/// MatchAllPattern
	/// }<pre>
	fn component_pattern_expression(&mut self) -> crate::com::github::javaparser::ast::expr::component_pattern_expr::ComponentPatternExpr {
		let mut ret: ComponentPatternExpr;
		if self.jj_2_35(2147483647) {
			ret = self.match_all_pattern_expression()?;
		} else {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				ABSTRACT => {
				},
				ASSERT => {
				},
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				_DEFAULT => {
				},
				DOUBLE => {
				},
				ENUM => {
				},
				FINAL => {
				},
				FLOAT => {
				},
				INT => {
				},
				LONG => {
				},
				NATIVE => {
				},
				NON_SEALED => {
				},
				PERMITS => {
				},
				PRIVATE => {
				},
				PROTECTED => {
				},
				PUBLIC => {
				},
				RECORD => {
				},
				SEALED => {
				},
				SHORT => {
				},
				STATIC => {
				},
				STRICTFP => {
				},
				SYNCHRONIZED => {
				},
				TRANSIENT => {
				},
				VOLATILE => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				IDENTIFIER => {
				},
				AT => {
				},
				UNNAMED_PLACEHOLDER => {
					ret = self.pattern_expression()?;
				},
				_ => {
					self.jj_la1[94] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://openjdk.java.net/jeps/375
	/// The instanceof grammar is extended accordingly:
	/// <pre>{@code
	/// TypePattern:
	/// LocalVariableDeclaration
	/// }<pre>
	fn type_pattern_expression(&mut self) -> crate::com::github::javaparser::ast::expr::type_pattern_expr::TypePatternExpr {
		let mut modifier: ModifierHolder;
		let mut r#type: Type;
		let mut name: SimpleName;
		modifier = self.modifiers()?;
		r#type = self.r#type(modifier.annotations)?;
		name = self.simple_name()?;
		{
			if "" != null {
				return TypePatternExpr::new(&self.range(r#type, &self.token()), modifier.modifiers, r#type, name);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://openjdk.org/jeps/440
	/// https://openjdk.org/jeps/456
	/// <pre><code>
	/// RecordPattern:
	/// ReferenceType ( [ComponentPatternList] )
	/// ComponentPatternList:
	/// ComponentPattern {, ComponentPattern }
	/// </code></pre>
	fn record_pattern_expression(&mut self) -> crate::com::github::javaparser::ast::expr::record_pattern_expr::RecordPatternExpr {
		let mut modifier: ModifierHolder;
		let mut r#type: ReferenceType;
		let mut pattern_list: NodeList<ComponentPatternExpr>;
		modifier = self.modifiers()?;
		r#type = self.reference_type(modifier.annotations)?;
		pattern_list = self.pattern_list()?;
		{
			if "" != null {
				return RecordPatternExpr::new(&self.range(r#type, &self.token()), modifier.modifiers, r#type, pattern_list);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se25/html/jls-14.html#jls-14.30
	/// https://openjdk.org/jeps/456
	/// <pre>{@code
	/// MatchAllPattern:
	/// _
	/// }<pre>
	fn match_all_pattern_expression(&mut self) -> crate::com::github::javaparser::ast::expr::match_all_pattern_expr::MatchAllPatternExpr {
		let mut modifier: ModifierHolder;
		modifier = self.modifiers()?;
		self.jj_consume_token(UNNAMED_PLACEHOLDER)?;
		{
			if "" != null {
				return MatchAllPatternExpr::new(&self.range(&self.token(), &self.token()), modifier.modifiers);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://openjdk.org/jeps/440
	/// <pre><code>
	/// PatternList:
	/// Pattern {, Pattern }
	/// </code></pre>
	fn pattern_list(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let mut pattern: ComponentPatternExpr;
		let ret: NodeList<ComponentPatternExpr> = NodeList::new();
		self.jj_consume_token(LPAREN)?;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			ABSTRACT => {
			},
			ASSERT => {
			},
			BOOLEAN => {
			},
			BYTE => {
			},
			CHAR => {
			},
			_DEFAULT => {
			},
			DOUBLE => {
			},
			ENUM => {
			},
			FINAL => {
			},
			FLOAT => {
			},
			INT => {
			},
			LONG => {
			},
			NATIVE => {
			},
			NON_SEALED => {
			},
			PERMITS => {
			},
			PRIVATE => {
			},
			PROTECTED => {
			},
			PUBLIC => {
			},
			RECORD => {
			},
			SEALED => {
			},
			SHORT => {
			},
			STATIC => {
			},
			STRICTFP => {
			},
			SYNCHRONIZED => {
			},
			TRANSIENT => {
			},
			VOLATILE => {
			},
			YIELD => {
			},
			REQUIRES => {
			},
			TO => {
			},
			WITH => {
			},
			OPEN => {
			},
			OPENS => {
			},
			USES => {
			},
			MODULE => {
			},
			EXPORTS => {
			},
			PROVIDES => {
			},
			TRANSITIVE => {
			},
			WHEN => {
			},
			IDENTIFIER => {
			},
			AT => {
			},
			UNNAMED_PLACEHOLDER => {
				pattern = self.component_pattern_expression()?;
				ret.add(pattern);
				'label_38: while true {
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						COMMA => {
						},
						_ => {
							self.jj_la1[95] = self.jj_gen;
							break 'label_38;
						}
					}
					self.jj_consume_token(COMMA)?;
					pattern = self.component_pattern_expression()?;
					ret.add(pattern);
				}
			},
			_ => {
				self.jj_la1[96] = self.jj_gen;
				;
			}
		}
		self.jj_consume_token(RPAREN)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// // Note that instanceof is a {@code RelationalExpression} within the JLS, which differs from JavaParser
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.20
	/// <pre>{@code
	/// RelationalExpression:
	/// ShiftExpression
	/// RelationalExpression < ShiftExpression
	/// RelationalExpression > ShiftExpression
	/// RelationalExpression <= ShiftExpression
	/// RelationalExpression >= ShiftExpression
	/// RelationalExpression instanceof ReferenceType
	/// }<pre>
	fn instance_of_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		let mut r#type: ReferenceType;
		let annotations: NodeList<AnnotationExpr>;
		let mut pattern: PatternExpr;
		ret = self.relational_expression()?;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			INSTANCEOF => {
				self.jj_consume_token(INSTANCEOF)?;
				if self.jj_2_36(2147483647) {
					pattern = self.pattern_expression()?;
					ret = InstanceOfExpr::new(&self.range(ret, &self.token()), ret, &pattern.get_type().as_reference_type()?, pattern);
				} else {
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						ASSERT => {
						},
						BOOLEAN => {
						},
						BYTE => {
						},
						CHAR => {
						},
						DOUBLE => {
						},
						ENUM => {
						},
						FLOAT => {
						},
						INT => {
						},
						LONG => {
						},
						PERMITS => {
						},
						RECORD => {
						},
						SEALED => {
						},
						SHORT => {
						},
						STRICTFP => {
						},
						YIELD => {
						},
						REQUIRES => {
						},
						TO => {
						},
						WITH => {
						},
						OPEN => {
						},
						OPENS => {
						},
						USES => {
						},
						MODULE => {
						},
						EXPORTS => {
						},
						PROVIDES => {
						},
						TRANSITIVE => {
						},
						WHEN => {
						},
						IDENTIFIER => {
						},
						AT => {
						},
						UNNAMED_PLACEHOLDER => {
							r#type = self.annotated_reference_type()?;
							ret = InstanceOfExpr::new(&self.range(ret, &self.token()), ret, r#type, null);
						},
						_ => {
							self.jj_la1[97] = self.jj_gen;
							self.jj_consume_token(-1)?;
							return Err(ParseException::new());
						}
					}
				}
			},
			_ => {
				self.jj_la1[98] = self.jj_gen;
				;
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// // Note that instanceof is a {@code RelationalExpression} within the JLS, which differs from JavaParser
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.20
	/// <pre>{@code
	/// RelationalExpression:
	/// ShiftExpression
	/// RelationalExpression < ShiftExpression
	/// RelationalExpression > ShiftExpression
	/// RelationalExpression <= ShiftExpression
	/// RelationalExpression >= ShiftExpression
	/// RelationalExpression instanceof ReferenceType
	/// }<pre>
	/// // Note that JDK 13/14 introduce pattern Matching for instanceof
	/// https://openjdk.java.net/jeps/375
	/// The instanceof grammar is extended accordingly:
	/// <pre>{@code
	/// RelationalExpression:
	/// ...
	/// RelationalExpression instanceof ReferenceType
	/// RelationalExpression instanceof Pattern
	/// Pattern:
	/// ReferenceType Identifier
	/// }<pre>
	fn relational_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		let mut right: Expression;
		let mut op: Operator;
		ret = self.shift_expression()?;
		'label_39: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				LT => {
				},
				GE => {
				},
				LE => {
				},
				GT => {
				},
				_ => {
					self.jj_la1[99] = self.jj_gen;
					break 'label_39;
				}
			}
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				LT => {
					self.jj_consume_token(LT)?;
					op = crate::com::github::javaparser::ast::expr::binary_expr::Operator::Less;
				},
				GT => {
					self.jj_consume_token(GT)?;
					op = crate::com::github::javaparser::ast::expr::binary_expr::Operator::Greater;
				},
				LE => {
					self.jj_consume_token(LE)?;
					op = crate::com::github::javaparser::ast::expr::binary_expr::Operator::LessEquals;
				},
				GE => {
					self.jj_consume_token(GE)?;
					op = crate::com::github::javaparser::ast::expr::binary_expr::Operator::GreaterEquals;
				},
				_ => {
					self.jj_la1[100] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
			right = self.shift_expression()?;
			ret = BinaryExpr::new(&self.range(ret, &self.token()), ret, right, op);
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.19
	/// <pre>{@code
	/// ShiftExpression:
	/// AdditiveExpression
	/// ShiftExpression << AdditiveExpression
	/// ShiftExpression >> AdditiveExpression
	/// ShiftExpression >>> AdditiveExpression
	/// }<pre>
	fn shift_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		let mut right: Expression;
		let mut op: Operator;
		ret = self.additive_expression()?;
		'label_40: while true {
			if self.jj_2_37(1) {} else {
				break 'label_40;
			}
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				LSHIFT => {
					self.jj_consume_token(LSHIFT)?;
					op = crate::com::github::javaparser::ast::expr::binary_expr::Operator::LeftShift;
				},
				_ => {
					self.jj_la1[101] = self.jj_gen;
					if self.jj_2_38(1) {
						self.r_s_i_g_n_e_d_s_h_i_f_t()?;
						op = crate::com::github::javaparser::ast::expr::binary_expr::Operator::SignedRightShift;
					} else if self.jj_2_39(1) {
						self.r_u_n_s_i_g_n_e_d_s_h_i_f_t()?;
						op = crate::com::github::javaparser::ast::expr::binary_expr::Operator::UnsignedRightShift;
					} else {
						self.jj_consume_token(-1)?;
						return Err(ParseException::new());
					}
				}
			}
			right = self.additive_expression()?;
			ret = BinaryExpr::new(&self.range(ret, &self.token()), ret, right, op);
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.18
	/// <pre>{@code
	/// AdditiveExpression:
	/// MultiplicativeExpression
	/// AdditiveExpression + MultiplicativeExpression
	/// AdditiveExpression - MultiplicativeExpression
	/// }<pre>
	fn additive_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		let mut right: Expression;
		let mut op: Operator;
		ret = self.multiplicative_expression()?;
		'label_41: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				PLUS => {
				},
				MINUS => {
				},
				_ => {
					self.jj_la1[102] = self.jj_gen;
					break 'label_41;
				}
			}
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				PLUS => {
					self.jj_consume_token(PLUS)?;
					op = crate::com::github::javaparser::ast::expr::binary_expr::Operator::Plus;
				},
				MINUS => {
					self.jj_consume_token(MINUS)?;
					op = crate::com::github::javaparser::ast::expr::binary_expr::Operator::Minus;
				},
				_ => {
					self.jj_la1[103] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
			right = self.multiplicative_expression()?;
			ret = BinaryExpr::new(&self.range(ret, &self.token()), ret, right, op);
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.17
	/// <pre>{@code
	/// MultiplicativeExpression:
	/// UnaryExpression
	/// MultiplicativeExpression * UnaryExpression
	/// MultiplicativeExpression / UnaryExpression
	/// MultiplicativeExpression % UnaryExpression
	/// }<pre>
	fn multiplicative_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		let mut right: Expression;
		let mut op: Operator;
		ret = self.unary_expression()?;
		'label_42: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				STAR => {
				},
				SLASH => {
				},
				REM => {
				},
				_ => {
					self.jj_la1[104] = self.jj_gen;
					break 'label_42;
				}
			}
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				STAR => {
					self.jj_consume_token(STAR)?;
					op = crate::com::github::javaparser::ast::expr::binary_expr::Operator::Multiply;
				},
				SLASH => {
					self.jj_consume_token(SLASH)?;
					op = crate::com::github::javaparser::ast::expr::binary_expr::Operator::Divide;
				},
				REM => {
					self.jj_consume_token(REM)?;
					op = crate::com::github::javaparser::ast::expr::binary_expr::Operator::Remainder;
				},
				_ => {
					self.jj_la1[105] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
			right = self.unary_expression()?;
			ret = BinaryExpr::new(&self.range(ret, &self.token()), ret, right, op);
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.15
	/// <pre>{@code
	/// UnaryExpression:
	/// PreIncrementExpression
	/// PreDecrementExpression
	/// + UnaryExpression
	/// - UnaryExpression
	/// UnaryExpressionNotPlusMinus
	/// PreIncrementExpression:
	/// ++ UnaryExpression
	/// PreDecrementExpression:
	/// -- UnaryExpression
	/// UnaryExpressionNotPlusMinus:
	/// PostfixExpression
	/// ~ UnaryExpression
	/// ! UnaryExpression
	/// CastExpression
	/// SwitchExpression
	/// }<pre>
	fn unary_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		let mut op: Operator;
		let mut begin: JavaToken = crate::com::github::javaparser::java_token::INVALID;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			INCR => {
				ret = self.pre_increment_expression()?;
			},
			DECR => {
				ret = self.pre_decrement_expression()?;
			},
			PLUS => {
			},
			MINUS => {
				match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
					PLUS => {
						self.jj_consume_token(PLUS)?;
						op = crate::com::github::javaparser::ast::expr::unary_expr::Operator::Plus;
						begin = self.token();
					},
					MINUS => {
						self.jj_consume_token(MINUS)?;
						op = crate::com::github::javaparser::ast::expr::unary_expr::Operator::Minus;
						begin = self.token();
					},
					_ => {
						self.jj_la1[106] = self.jj_gen;
						self.jj_consume_token(-1)?;
						return Err(ParseException::new());
					}
				}
				ret = self.unary_expression()?;
				ret = UnaryExpr::new(&self.range(begin, &self.token()), ret, op);
			},
			ASSERT => {
			},
			BOOLEAN => {
			},
			BYTE => {
			},
			CHAR => {
			},
			DOUBLE => {
			},
			ENUM => {
			},
			FALSE => {
			},
			FLOAT => {
			},
			INT => {
			},
			LONG => {
			},
			NEW => {
			},
			NULL => {
			},
			PERMITS => {
			},
			RECORD => {
			},
			SEALED => {
			},
			SHORT => {
			},
			STRICTFP => {
			},
			SUPER => {
			},
			SWITCH => {
			},
			THIS => {
			},
			TRUE => {
			},
			VOID => {
			},
			YIELD => {
			},
			REQUIRES => {
			},
			TO => {
			},
			WITH => {
			},
			OPEN => {
			},
			OPENS => {
			},
			USES => {
			},
			MODULE => {
			},
			EXPORTS => {
			},
			PROVIDES => {
			},
			TRANSITIVE => {
			},
			WHEN => {
			},
			LONG_LITERAL => {
			},
			INTEGER_LITERAL => {
			},
			FLOATING_POINT_LITERAL => {
			},
			CHARACTER_LITERAL => {
			},
			STRING_LITERAL => {
			},
			TEXT_BLOCK_LITERAL => {
			},
			IDENTIFIER => {
			},
			LPAREN => {
			},
			AT => {
			},
			BANG => {
			},
			TILDE => {
			},
			UNNAMED_PLACEHOLDER => {
				ret = self.unary_expression_not_plus_minus()?;
			},
			_ => {
				self.jj_la1[107] = self.jj_gen;
				self.jj_consume_token(-1)?;
				return Err(ParseException::new());
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.15
	/// <pre>{@code
	/// PreIncrementExpression:
	/// ++ UnaryExpression
	/// }<pre>
	fn pre_increment_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		let mut begin: JavaToken = crate::com::github::javaparser::java_token::INVALID;
		self.jj_consume_token(INCR)?;
		begin = self.token();
		ret = self.unary_expression()?;
		ret = UnaryExpr::new(&self.range(begin, &self.token()), ret, crate::com::github::javaparser::ast::expr::unary_expr::Operator::PrefixIncrement);
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.15
	/// <pre>{@code
	/// PreDecrementExpression:
	/// -- UnaryExpression
	/// }<pre>
	fn pre_decrement_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		let mut begin: JavaToken;
		self.jj_consume_token(DECR)?;
		begin = self.token();
		ret = self.unary_expression()?;
		ret = UnaryExpr::new(&self.range(begin, &self.token()), ret, crate::com::github::javaparser::ast::expr::unary_expr::Operator::PrefixDecrement);
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.15
	/// <pre>{@code
	/// UnaryExpressionNotPlusMinus:
	/// PostfixExpression
	/// ~ UnaryExpression
	/// ! UnaryExpression
	/// CastExpression
	/// SwitchExpression
	/// }<pre>
	fn unary_expression_not_plus_minus(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		let mut op: Operator;
		let mut begin: JavaToken = crate::com::github::javaparser::java_token::INVALID;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			BANG => {
			},
			TILDE => {
				match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
					TILDE => {
						self.jj_consume_token(TILDE)?;
						op = crate::com::github::javaparser::ast::expr::unary_expr::Operator::BitwiseComplement;
						begin = self.token();
					},
					BANG => {
						self.jj_consume_token(BANG)?;
						op = crate::com::github::javaparser::ast::expr::unary_expr::Operator::LogicalComplement;
						begin = self.token();
					},
					_ => {
						self.jj_la1[108] = self.jj_gen;
						self.jj_consume_token(-1)?;
						return Err(ParseException::new());
					}
				}
				ret = self.unary_expression()?;
				ret = UnaryExpr::new(&self.range(begin, &self.token()), ret, op);
			},
			_ => {
				self.jj_la1[109] = self.jj_gen;
				if self.jj_2_40(2147483647) {
					ret = self.cast_expression()?;
				} else {
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						ASSERT => {
						},
						BOOLEAN => {
						},
						BYTE => {
						},
						CHAR => {
						},
						DOUBLE => {
						},
						ENUM => {
						},
						FALSE => {
						},
						FLOAT => {
						},
						INT => {
						},
						LONG => {
						},
						NEW => {
						},
						NULL => {
						},
						PERMITS => {
						},
						RECORD => {
						},
						SEALED => {
						},
						SHORT => {
						},
						STRICTFP => {
						},
						SUPER => {
						},
						THIS => {
						},
						TRUE => {
						},
						VOID => {
						},
						YIELD => {
						},
						REQUIRES => {
						},
						TO => {
						},
						WITH => {
						},
						OPEN => {
						},
						OPENS => {
						},
						USES => {
						},
						MODULE => {
						},
						EXPORTS => {
						},
						PROVIDES => {
						},
						TRANSITIVE => {
						},
						WHEN => {
						},
						LONG_LITERAL => {
						},
						INTEGER_LITERAL => {
						},
						FLOATING_POINT_LITERAL => {
						},
						CHARACTER_LITERAL => {
						},
						STRING_LITERAL => {
						},
						TEXT_BLOCK_LITERAL => {
						},
						IDENTIFIER => {
						},
						LPAREN => {
						},
						AT => {
						},
						UNNAMED_PLACEHOLDER => {
							ret = self.postfix_expression()?;
						},
						SWITCH => {
							ret = self.switch_expression()?;
						},
						_ => {
							self.jj_la1[110] = self.jj_gen;
							self.jj_consume_token(-1)?;
							return Err(ParseException::new());
						}
					}
				}
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.15
	/// <pre>{@code
	/// PostfixExpression:
	/// Primary
	/// ExpressionName
	/// PostIncrementExpression
	/// PostDecrementExpression
	/// }<pre>
	fn postfix_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		let mut op: Operator;
		ret = self.primary_expression()?;
		if self.jj_2_41(2) {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				INCR => {
					self.jj_consume_token(INCR)?;
					op = crate::com::github::javaparser::ast::expr::unary_expr::Operator::PostfixIncrement;
				},
				DECR => {
					self.jj_consume_token(DECR)?;
					op = crate::com::github::javaparser::ast::expr::unary_expr::Operator::PostfixDecrement;
				},
				_ => {
					self.jj_la1[111] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
			ret = UnaryExpr::new(&self.range(ret, &self.token()), ret, op);
		} else {
			;
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.16
	/// <pre>{@code
	/// CastExpression:
	/// ( PrimitiveType ) UnaryExpression
	/// ( ReferenceType {AdditionalBound} ) UnaryExpressionNotPlusMinus
	/// ( ReferenceType {AdditionalBound} ) LambdaExpression
	/// }<pre>
	/// For Convenience:
	/// <pre>{@code
	/// AdditionalBound:
	/// & InterfaceType
	/// }<pre>
	fn cast_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		let mut reference_type: ReferenceType;
		let mut primitive_type: PrimitiveType;
		let mut begin: JavaToken = crate::com::github::javaparser::java_token::INVALID;
		let mut annotations: NodeList<AnnotationExpr>;
		let mut types_of_multi_cast: NodeList<ReferenceType> = self.empty_node_list();
		self.jj_consume_token(LPAREN)?;
		begin = self.token();
		annotations = self.annotations()?;
		if self.jj_2_42(2) {
			primitive_type = self.primitive_type(annotations)?;
			self.jj_consume_token(RPAREN)?;
			ret = self.unary_expression()?;
			ret = CastExpr::new(&self.range(begin, &self.token()), primitive_type, ret);
		} else {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				ASSERT => {
				},
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				DOUBLE => {
				},
				ENUM => {
				},
				FLOAT => {
				},
				INT => {
				},
				LONG => {
				},
				PERMITS => {
				},
				RECORD => {
				},
				SEALED => {
				},
				SHORT => {
				},
				STRICTFP => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				IDENTIFIER => {
				},
				UNNAMED_PLACEHOLDER => {
					// ( ReferenceType {AdditionalBound} ) UnaryExpressionNotPlusMinus
					// ( ReferenceType {AdditionalBound} ) LambdaExpression
					reference_type = self.reference_type(annotations)?;
					types_of_multi_cast = self.add(types_of_multi_cast, reference_type);
					'label_43: while true {
						match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
							BIT_AND => {
							},
							_ => {
								self.jj_la1[112] = self.jj_gen;
								break 'label_43;
							}
						}
						self.jj_consume_token(BIT_AND)?;
						reference_type = self.annotated_reference_type()?;
						types_of_multi_cast = self.add(types_of_multi_cast, reference_type);
					}
					self.jj_consume_token(RPAREN)?;
					ret = self.unary_expression_not_plus_minus()?;
					if types_of_multi_cast.size() > 1 {
						ret = CastExpr::new(&self.range(begin, &self.token()), IntersectionType::new(&self.range(&types_of_multi_cast.get(0), &types_of_multi_cast.get(types_of_multi_cast.size() - 1)), types_of_multi_cast), ret);
					} else {
						ret = CastExpr::new(&self.range(begin, &self.token()), reference_type, ret);
					}
				},
				_ => {
					self.jj_la1[113] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.8
	/// <pre>{@code
	/// Primary:
	/// PrimaryNoNewArray
	/// ArrayCreationExpression
	/// PrimaryNoNewArray:
	/// Literal
	/// ClassLiteral
	/// this
	/// TypeName . this
	/// ( Expression )
	/// ClassInstanceCreationExpression
	/// FieldAccess
	/// ArrayAccess
	/// MethodInvocation
	/// MethodReference
	/// }<pre>
	fn primary_expression(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		ret = self.primary_prefix()?;
		'label_44: while true {
			if self.jj_2_43(2) {} else {
				break 'label_44;
			}
			ret = self.primary_suffix(ret)?;
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// // TODO: Unclear exactly which part of the JLS this relates to - a JavaParser-specific thing with no 1:1 mapping, perhaps?
	fn primary_expression_without_super_suffix(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		ret = self.primary_prefix()?;
		'label_45: while true {
			if self.jj_2_44(2147483647) {} else {
				break 'label_45;
			}
			ret = self.primary_suffix_without_super(ret)?;
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// // TODO: Unclear exactly which part of the JLS this relates to - a JavaParser-specific thing with no 1:1 mapping, perhaps?
	fn primary_prefix(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression = null;
		let mut name: SimpleName;
		let mut type_args: RangedList<Type> = RangedList<Type>::new(null);
		let mut args: NodeList<Expression> = self.empty_node_list();
		let mut params: NodeList<Parameter> = self.empty_node_list();
		let mut has_args: bool = false;
		let is_lambda: bool = false;
		let mut r#type: Type;
		let mut begin: JavaToken;
		let p: Parameter = null;
		let id: SimpleName = null;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			FALSE => {
			},
			NULL => {
			},
			TRUE => {
			},
			LONG_LITERAL => {
			},
			INTEGER_LITERAL => {
			},
			FLOATING_POINT_LITERAL => {
			},
			CHARACTER_LITERAL => {
			},
			STRING_LITERAL => {
			},
			TEXT_BLOCK_LITERAL => {
				ret = self.literal()?;
			},
			THIS => {
				self.jj_consume_token(THIS)?;
				ret = ThisExpr::new(&self.token_range(), null);
			},
			SUPER => {
				self.jj_consume_token(SUPER)?;
				ret = SuperExpr::new(&self.token_range(), null);
				match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
					DOT => {
						self.jj_consume_token(DOT)?;
						match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
							LT => {
								type_args = self.type_arguments()?;
							},
							_ => {
								self.jj_la1[114] = self.jj_gen;
								;
							}
						}
						name = self.simple_name()?;
						match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
							LPAREN => {
								args = self.arguments()?;
								has_args = true;
							},
							_ => {
								self.jj_la1[115] = self.jj_gen;
								;
							}
						}
						if has_args {
							ret = MethodCallExpr::new(&self.range(ret, &self.token()), ret, type_args.list, name, args);
						} else {
							ret = FieldAccessExpr::new(&self.range(ret, &self.token()), ret, &self.empty_node_list(), name);
						}
					},
					DOUBLECOLON => {
						self.jj_consume_token(DOUBLECOLON)?;
						match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
							LT => {
								type_args = self.type_arguments()?;
							},
							_ => {
								self.jj_la1[116] = self.jj_gen;
								;
							}
						}
						match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
							ASSERT => {
							},
							ENUM => {
							},
							PERMITS => {
							},
							RECORD => {
							},
							SEALED => {
							},
							STRICTFP => {
							},
							YIELD => {
							},
							REQUIRES => {
							},
							TO => {
							},
							WITH => {
							},
							OPEN => {
							},
							OPENS => {
							},
							USES => {
							},
							MODULE => {
							},
							EXPORTS => {
							},
							PROVIDES => {
							},
							TRANSITIVE => {
							},
							WHEN => {
							},
							IDENTIFIER => {
							},
							UNNAMED_PLACEHOLDER => {
								self.identifier()?;
							},
							NEW => {
								self.jj_consume_token(NEW)?;
							},
							_ => {
								self.jj_la1[117] = self.jj_gen;
								self.jj_consume_token(-1)?;
								return Err(ParseException::new());
							}
						}
						ret = MethodReferenceExpr::new(&self.range(ret, &self.token()), ret, type_args.list, self.token.image);
					},
					_ => {
						self.jj_la1[118] = self.jj_gen;
						self.jj_consume_token(-1)?;
						return Err(ParseException::new());
					}
				}
			},
			LPAREN => {
				self.jj_consume_token(LPAREN)?;
				begin = self.token();
				match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
					RPAREN => {
						self.jj_consume_token(RPAREN)?;
						ret = LambdaExpr::new(&self.range(begin, &self.token()), params, BlockStmt::new(), true);
					},
					_ => {
						self.jj_la1[119] = self.jj_gen;
						if self.jj_2_45(2147483647) {
							params = self.lambda_parameters()?;
							self.jj_consume_token(RPAREN)?;
							ret = LambdaExpr::new(&self.range(begin, &self.token()), params, BlockStmt::new(), true);
						} else if self.jj_2_46(2147483647) {
							params = self.inferred_lambda_parameters()?;
							self.jj_consume_token(RPAREN)?;
							ret = LambdaExpr::new(&self.range(begin, &self.token()), params, BlockStmt::new(), true);
						} else {
							match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
								ASSERT => {
								},
								BOOLEAN => {
								},
								BYTE => {
								},
								CHAR => {
								},
								DOUBLE => {
								},
								ENUM => {
								},
								FALSE => {
								},
								FLOAT => {
								},
								INT => {
								},
								LONG => {
								},
								NEW => {
								},
								NULL => {
								},
								PERMITS => {
								},
								RECORD => {
								},
								SEALED => {
								},
								SHORT => {
								},
								STRICTFP => {
								},
								SUPER => {
								},
								SWITCH => {
								},
								THIS => {
								},
								TRUE => {
								},
								VOID => {
								},
								YIELD => {
								},
								REQUIRES => {
								},
								TO => {
								},
								WITH => {
								},
								OPEN => {
								},
								OPENS => {
								},
								USES => {
								},
								MODULE => {
								},
								EXPORTS => {
								},
								PROVIDES => {
								},
								TRANSITIVE => {
								},
								WHEN => {
								},
								LONG_LITERAL => {
								},
								INTEGER_LITERAL => {
								},
								FLOATING_POINT_LITERAL => {
								},
								CHARACTER_LITERAL => {
								},
								STRING_LITERAL => {
								},
								TEXT_BLOCK_LITERAL => {
								},
								IDENTIFIER => {
								},
								LPAREN => {
								},
								AT => {
								},
								BANG => {
								},
								TILDE => {
								},
								INCR => {
								},
								DECR => {
								},
								PLUS => {
								},
								MINUS => {
								},
								UNNAMED_PLACEHOLDER => {
									// This could still be a lambda expression, but this is handled after matching -> elsewhere
									ret = self.expression()?;
									self.jj_consume_token(RPAREN)?;
									ret = EnclosedExpr::new(&self.range(begin, &self.token()), ret);
								},
								_ => {
									self.jj_la1[120] = self.jj_gen;
									self.jj_consume_token(-1)?;
									return Err(ParseException::new());
								}
							}
						}
					}
				}
			},
			NEW => {
				ret = self.allocation_expression(null)?;
			},
			_ => {
				self.jj_la1[124] = self.jj_gen;
				if self.jj_2_47(2147483647) {
					r#type = self.result_type(&self.empty_node_list())?;
					self.jj_consume_token(DOT)?;
					self.jj_consume_token(CLASS)?;
					ret = ClassExpr::new(&self.range(r#type, &self.token()), r#type);
				} else if self.jj_2_48(2147483647) {
					r#type = self.annotated_type()?;
					self.jj_consume_token(DOUBLECOLON)?;
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						LT => {
							type_args = self.type_arguments()?;
						},
						_ => {
							self.jj_la1[121] = self.jj_gen;
							;
						}
					}
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						ASSERT => {
						},
						ENUM => {
						},
						PERMITS => {
						},
						RECORD => {
						},
						SEALED => {
						},
						STRICTFP => {
						},
						YIELD => {
						},
						REQUIRES => {
						},
						TO => {
						},
						WITH => {
						},
						OPEN => {
						},
						OPENS => {
						},
						USES => {
						},
						MODULE => {
						},
						EXPORTS => {
						},
						PROVIDES => {
						},
						TRANSITIVE => {
						},
						WHEN => {
						},
						IDENTIFIER => {
						},
						UNNAMED_PLACEHOLDER => {
							self.identifier()?;
						},
						NEW => {
							self.jj_consume_token(NEW)?;
						},
						_ => {
							self.jj_la1[122] = self.jj_gen;
							self.jj_consume_token(-1)?;
							return Err(ParseException::new());
						}
					}
					ret = TypeExpr::new(&self.range(r#type, r#type), r#type);
					ret = MethodReferenceExpr::new(&self.range(ret, &self.token()), ret, type_args.list, self.token.image);
				} else {
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						ASSERT => {
						},
						ENUM => {
						},
						PERMITS => {
						},
						RECORD => {
						},
						SEALED => {
						},
						STRICTFP => {
						},
						YIELD => {
						},
						REQUIRES => {
						},
						TO => {
						},
						WITH => {
						},
						OPEN => {
						},
						OPENS => {
						},
						USES => {
						},
						MODULE => {
						},
						EXPORTS => {
						},
						PROVIDES => {
						},
						TRANSITIVE => {
						},
						WHEN => {
						},
						IDENTIFIER => {
						},
						UNNAMED_PLACEHOLDER => {
							name = self.simple_name()?;
							begin = self.token();
							match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
								LPAREN => {
									args = self.arguments()?;
									has_args = true;
								},
								_ => {
									self.jj_la1[123] = self.jj_gen;
									;
								}
							}
							if has_args {
								ret = MethodCallExpr::new(&self.range(begin, &self.token()), null, null, name, args);
							} else {
								ret = NameExpr::new(name);
							}
						},
						_ => {
							self.jj_la1[125] = self.jj_gen;
							self.jj_consume_token(-1)?;
							return Err(ParseException::new());
						}
					}
				}
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// // TODO: Unclear exactly which part of the JLS this relates to - a JavaParser-specific thing with no 1:1 mapping, perhaps?
	fn primary_suffix(&mut self, scope: &crate::com::github::javaparser::ast::expr::expression::Expression) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		if self.jj_2_49(2) {
			ret = self.primary_suffix_without_super(scope)?;
		} else {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				DOT => {
					self.jj_consume_token(DOT)?;
					self.jj_consume_token(SUPER)?;
					ret = SuperExpr::new(&self.range(scope, &self.token()), &self.scope_to_name(scope)?);
				},
				_ => {
					self.jj_la1[126] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// // TODO: Unclear exactly which part of the JLS this relates to - a JavaParser-specific thing with no 1:1 mapping, perhaps?
	fn primary_suffix_without_super(&mut self, scope: &crate::com::github::javaparser::ast::expr::expression::Expression) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		let mut type_args: RangedList<Type> = RangedList<Type>::new(null);
		let mut args: NodeList<Expression> = self.empty_node_list();
		let mut has_args: bool = false;
		let mut name: SimpleName;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			DOT => {
				self.jj_consume_token(DOT)?;
				match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
					THIS => {
						self.jj_consume_token(THIS)?;
						ret = ThisExpr::new(&self.range(scope, &self.token()), &self.scope_to_name(scope)?);
					},
					NEW => {
						ret = self.allocation_expression(scope)?;
					},
					_ => {
						self.jj_la1[129] = self.jj_gen;
						if self.jj_2_50(2147483647) {
							match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
								LT => {
									type_args = self.type_arguments()?;
								},
								_ => {
									self.jj_la1[127] = self.jj_gen;
									;
								}
							}
							name = self.simple_name()?;
							match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
								LPAREN => {
									args = self.arguments()?;
									has_args = true;
								},
								_ => {
									self.jj_la1[128] = self.jj_gen;
									;
								}
							}
							if has_args {
								ret = MethodCallExpr::new(&self.range(scope, &self.token()), scope, type_args.list, name, args);
							} else {
								ret = FieldAccessExpr::new(&self.range(scope, &self.token()), scope, type_args.list, name);
							}
						} else {
							self.jj_consume_token(-1)?;
							return Err(ParseException::new());
						}
					}
				}
			},
			LBRACKET => {
				self.jj_consume_token(LBRACKET)?;
				ret = self.expression()?;
				self.jj_consume_token(RBRACKET)?;
				ret = ArrayAccessExpr::new(&self.range(scope, &self.token()), scope, ret);
			},
			_ => {
				self.jj_la1[130] = self.jj_gen;
				self.jj_consume_token(-1)?;
				return Err(ParseException::new());
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Note that a Long Literal is defined as an {@code IntegerLiteral}, suffixed by "L"
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-3.html#jls-3.10.1
	/// <pre>{@code
	/// Literal:
	/// IntegerLiteral
	/// FloatingPointLiteral
	/// BooleanLiteral
	/// CharacterLiteral
	/// StringLiteral
	/// TextBlock
	/// NullLiteral
	/// }</pre>
	fn literal(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			INTEGER_LITERAL => {
				self.jj_consume_token(INTEGER_LITERAL)?;
				ret = IntegerLiteralExpr::new(&self.token_range(), self.token.image);
			},
			LONG_LITERAL => {
				self.jj_consume_token(LONG_LITERAL)?;
				ret = LongLiteralExpr::new(&self.token_range(), self.token.image);
			},
			FLOATING_POINT_LITERAL => {
				self.jj_consume_token(FLOATING_POINT_LITERAL)?;
				ret = DoubleLiteralExpr::new(&self.token_range(), self.token.image);
			},
			CHARACTER_LITERAL => {
				self.jj_consume_token(CHARACTER_LITERAL)?;
				ret = CharLiteralExpr::new(&self.token_range(), &self.unquote(self.token.image));
			},
			STRING_LITERAL => {
				self.jj_consume_token(STRING_LITERAL)?;
				ret = StringLiteralExpr::new(&self.token_range(), &self.unquote(self.token.image));
			},
			TEXT_BLOCK_LITERAL => {
				self.jj_consume_token(TEXT_BLOCK_LITERAL)?;
				ret = TextBlockLiteralExpr::new(&self.token_range(), &self.un_triple_quote(self.token.image));
			},
			FALSE => {
			},
			TRUE => {
				ret = self.boolean_literal()?;
			},
			NULL => {
				ret = self.null_literal()?;
			},
			_ => {
				self.jj_la1[131] = self.jj_gen;
				self.jj_consume_token(-1)?;
				return Err(ParseException::new());
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-3.html#jls-3.10.3
	/// <pre>{@code
	/// BooleanLiteral:
	/// (one of)
	/// true false
	/// }</pre>
	fn boolean_literal(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			TRUE => {
				self.jj_consume_token(TRUE)?;
				ret = BooleanLiteralExpr::new(&self.token_range(), true);
			},
			FALSE => {
				self.jj_consume_token(FALSE)?;
				ret = BooleanLiteralExpr::new(&self.token_range(), false);
			},
			_ => {
				self.jj_la1[132] = self.jj_gen;
				self.jj_consume_token(-1)?;
				return Err(ParseException::new());
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-3.html#jls-3.10.8
	/// <pre>{@code
	/// NullLiteral:
	/// null
	/// }</pre>
	fn null_literal(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		self.jj_consume_token(NULL)?;
		{
			if "" != null {
				return NullLiteralExpr::new(&self.token_range());
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.12
	/// <pre>{@code
	/// MethodInvocation:
	/// MethodName ( [ArgumentList] )
	/// TypeName . [TypeArguments] Identifier ( [ArgumentList] )
	/// ExpressionName . [TypeArguments] Identifier ( [ArgumentList] )
	/// Primary . [TypeArguments] Identifier ( [ArgumentList] )
	/// super . [TypeArguments] Identifier ( [ArgumentList] )
	/// TypeName . super . [TypeArguments] Identifier ( [ArgumentList] )
	/// ArgumentList:
	/// Expression {, Expression}
	/// }</pre>
	fn arguments(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let mut ret: NodeList<Expression> = self.empty_node_list();
		self.jj_consume_token(LPAREN)?;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			ASSERT => {
			},
			BOOLEAN => {
			},
			BYTE => {
			},
			CHAR => {
			},
			DOUBLE => {
			},
			ENUM => {
			},
			FALSE => {
			},
			FLOAT => {
			},
			INT => {
			},
			LONG => {
			},
			NEW => {
			},
			NULL => {
			},
			PERMITS => {
			},
			RECORD => {
			},
			SEALED => {
			},
			SHORT => {
			},
			STRICTFP => {
			},
			SUPER => {
			},
			SWITCH => {
			},
			THIS => {
			},
			TRUE => {
			},
			VOID => {
			},
			YIELD => {
			},
			REQUIRES => {
			},
			TO => {
			},
			WITH => {
			},
			OPEN => {
			},
			OPENS => {
			},
			USES => {
			},
			MODULE => {
			},
			EXPORTS => {
			},
			PROVIDES => {
			},
			TRANSITIVE => {
			},
			WHEN => {
			},
			LONG_LITERAL => {
			},
			INTEGER_LITERAL => {
			},
			FLOATING_POINT_LITERAL => {
			},
			CHARACTER_LITERAL => {
			},
			STRING_LITERAL => {
			},
			TEXT_BLOCK_LITERAL => {
			},
			IDENTIFIER => {
			},
			LPAREN => {
			},
			AT => {
			},
			BANG => {
			},
			TILDE => {
			},
			INCR => {
			},
			DECR => {
			},
			PLUS => {
			},
			MINUS => {
			},
			UNNAMED_PLACEHOLDER => {
				ret = self.argument_list()?;
			},
			_ => {
				self.jj_la1[133] = self.jj_gen;
				;
			}
		}
		self.jj_consume_token(RPAREN)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.12
	/// <pre>{@code
	/// ArgumentList:
	/// Expression {, Expression}
	/// }</pre>
	fn argument_list(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let ret: NodeList<Expression> = self.empty_node_list();
		let mut expr: Expression;
		expr = self.expression()?;
		ret.add(expr);
		'label_46: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				COMMA => {
				},
				_ => {
					self.jj_la1[134] = self.jj_gen;
					break 'label_46;
				}
			}
			self.jj_consume_token(COMMA)?;
			expr = self.expression()?;
			ret.add(expr);
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.9
	/// <pre>{@code
	/// ClassInstanceCreationExpression:
	/// UnqualifiedClassInstanceCreationExpression
	/// ExpressionName . UnqualifiedClassInstanceCreationExpression
	/// Primary . UnqualifiedClassInstanceCreationExpression
	/// UnqualifiedClassInstanceCreationExpression:
	/// new [TypeArguments] ClassOrInterfaceTypeToInstantiate ( [ArgumentList] ) [ClassBody]
	/// ClassOrInterfaceTypeToInstantiate:
	/// {Annotation} Identifier {. {Annotation} Identifier} [TypeArgumentsOrDiamond]
	/// TypeArgumentsOrDiamond:
	/// TypeArguments
	/// <>
	/// }</pre>
	/// For Convenience:
	/// <pre>{@code
	/// ArgumentList:
	/// Expression {, Expression}
	/// }</pre>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.10
	/// <pre>{@code
	/// ArrayCreationExpression:
	/// new PrimitiveType DimExprs [Dims]
	/// new ClassOrInterfaceType DimExprs [Dims]
	/// new PrimitiveType Dims ArrayInitializer
	/// new ClassOrInterfaceType Dims ArrayInitializer
	/// DimExprs:
	/// DimExpr {DimExpr}
	/// DimExpr:
	/// {Annotation} [ Expression ]
	/// }</pre>
	/// For Convenience:
	/// <pre>{@code
	/// Dims:
	/// {Annotation} [ ] {{Annotation} [ ]}
	/// }</pre>
	fn allocation_expression(&mut self, scope: &crate::com::github::javaparser::ast::expr::expression::Expression) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		let mut r#type: Type;
		let mut type_args: RangedList<Type> = RangedList<Type>::new(null);
		let mut anonymous_body: NodeList<BodyDeclaration<?>> = null;
		let mut args: NodeList<Expression>;
		let mut begin: JavaToken = crate::com::github::javaparser::java_token::INVALID;
		let mut annotations: NodeList<AnnotationExpr> = NodeList<AnnotationExpr>::new();
		self.jj_consume_token(NEW)?;
		if scope == null {
			begin = self.token();
		} else {
			begin = self.or_if_invalid(begin, scope);
		}
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			LT => {
				type_args = self.type_arguments()?;
			},
			_ => {
				self.jj_la1[135] = self.jj_gen;
				;
			}
		}
		annotations = self.annotations()?;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			BOOLEAN => {
			},
			BYTE => {
			},
			CHAR => {
			},
			DOUBLE => {
			},
			FLOAT => {
			},
			INT => {
			},
			LONG => {
			},
			SHORT => {
				// new array of primitives
				r#type = self.primitive_type(annotations)?;
				ret = self.array_creation(begin, r#type)?;
			},
			ASSERT => {
			},
			ENUM => {
			},
			PERMITS => {
			},
			RECORD => {
			},
			SEALED => {
			},
			STRICTFP => {
			},
			YIELD => {
			},
			REQUIRES => {
			},
			TO => {
			},
			WITH => {
			},
			OPEN => {
			},
			OPENS => {
			},
			USES => {
			},
			MODULE => {
			},
			EXPORTS => {
			},
			PROVIDES => {
			},
			TRANSITIVE => {
			},
			WHEN => {
			},
			IDENTIFIER => {
			},
			UNNAMED_PLACEHOLDER => {
				// new reference type e.g. class (or an array of those)
				r#type = self.class_or_interface_type(annotations)?;
				match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
					LBRACKET => {
					},
					AT => {
						// new Integer[6] -- the array doesn't have parameters.
						ret = self.array_creation(begin, r#type)?;
					},
					LPAREN => {
						// new Integer(6) -- not an array if parameters being passed.
						args = self.arguments()?;
						if self.jj_2_51(2) {
							anonymous_body = self.class_or_interface_body()?;
						} else {
							;
						}
						ret = ObjectCreationExpr::new(&self.range(begin, &self.token()), scope, r#type as ClassOrInterfaceType, type_args.list, args, anonymous_body);
					},
					_ => {
						self.jj_la1[136] = self.jj_gen;
						self.jj_consume_token(-1)?;
						return Err(ParseException::new());
					}
				}
			},
			_ => {
				self.jj_la1[137] = self.jj_gen;
				self.jj_consume_token(-1)?;
				return Err(ParseException::new());
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.10
	/// <pre>{@code
	/// ArrayCreationExpression:
	/// new PrimitiveType DimExprs [Dims]
	/// new ClassOrInterfaceType DimExprs [Dims]
	/// new PrimitiveType Dims ArrayInitializer
	/// new ClassOrInterfaceType Dims ArrayInitializer
	/// DimExprs:
	/// DimExpr {DimExpr}
	/// DimExpr:
	/// {Annotation} [ Expression ]
	/// }</pre>
	/// For Convenience:
	/// <pre>{@code
	/// Dims:
	/// {Annotation} [ ] {{Annotation} [ ]}
	/// }</pre>
	fn array_creation(&mut self, begin: &crate::com::github::javaparser::java_token::JavaToken, r#type: &crate::com::github::javaparser::ast::r#type::r#type::Type) -> crate::com::github::javaparser::ast::expr::array_creation_expr::ArrayCreationExpr {
		let mut expr: Expression = null;
		let mut array_initializer_expr: ArrayInitializerExpr = null;
		let mut inits: NodeList<Expression> = self.empty_node_list();
		let mut accum: List = ArrayList::new();
		let mut annotations: NodeList<AnnotationExpr> = NodeList<AnnotationExpr>::new();
		let mut array_creation_level_start: JavaToken = crate::com::github::javaparser::java_token::INVALID;
		let level_ranges: List = ArrayList::new();
		'label_47: while true {
			annotations = self.annotations()?;
			self.jj_consume_token(LBRACKET)?;
			array_creation_level_start = if annotations.is_empty() { self.token() } else { self.or_if_invalid(array_creation_level_start, &annotations.get(0)) };
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				ASSERT => {
				},
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				DOUBLE => {
				},
				ENUM => {
				},
				FALSE => {
				},
				FLOAT => {
				},
				INT => {
				},
				LONG => {
				},
				NEW => {
				},
				NULL => {
				},
				PERMITS => {
				},
				RECORD => {
				},
				SEALED => {
				},
				SHORT => {
				},
				STRICTFP => {
				},
				SUPER => {
				},
				SWITCH => {
				},
				THIS => {
				},
				TRUE => {
				},
				VOID => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				LONG_LITERAL => {
				},
				INTEGER_LITERAL => {
				},
				FLOATING_POINT_LITERAL => {
				},
				CHARACTER_LITERAL => {
				},
				STRING_LITERAL => {
				},
				TEXT_BLOCK_LITERAL => {
				},
				IDENTIFIER => {
				},
				LPAREN => {
				},
				AT => {
				},
				BANG => {
				},
				TILDE => {
				},
				INCR => {
				},
				DECR => {
				},
				PLUS => {
				},
				MINUS => {
				},
				UNNAMED_PLACEHOLDER => {
					expr = self.expression()?;
				},
				_ => {
					self.jj_la1[138] = self.jj_gen;
					;
				}
			}
			accum = self.add(accum, annotations);
			inits = self.add(inits, expr);
			annotations = null;
			expr = null;
			self.jj_consume_token(RBRACKET)?;
			level_ranges.add(&self.range(array_creation_level_start, &self.token()));
			if self.jj_2_52(2) {} else {
				break 'label_47;
			}
		}
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			LBRACE => {
				array_initializer_expr = self.array_initializer()?;
			},
			_ => {
				self.jj_la1[139] = self.jj_gen;
				;
			}
		}
		{
			if "" != null {
				return self.juggle_array_creation(&self.range(begin, &self.token()), level_ranges, r#type, inits, accum, array_initializer_expr);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/*
	 * Statement syntax follows.
	 */
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.5
	/// <pre>{@code
	/// Statement:
	/// StatementWithoutTrailingSubstatement
	/// LabeledStatement
	/// IfThenStatement
	/// IfThenElseStatement
	/// WhileStatement
	/// ForStatement
	/// StatementNoShortIf:
	/// StatementWithoutTrailingSubstatement
	/// LabeledStatementNoShortIf
	/// IfThenElseStatementNoShortIf
	/// WhileStatementNoShortIf
	/// ForStatementNoShortIf
	/// StatementWithoutTrailingSubstatement:
	/// Block
	/// EmptyStatement
	/// ExpressionStatement
	/// AssertStatement
	/// SwitchStatement
	/// DoStatement
	/// BreakStatement
	/// ContinueStatement
	/// ReturnStatement
	/// SynchronizedStatement
	/// ThrowStatement
	/// TryStatement
	/// YieldStatement
	/// }</pre>
	fn statement(&mut self) -> crate::com::github::javaparser::ast::stmt::statement::Statement {
		let mut ret: Statement;
		let r0 = 'try0: {
			if self.jj_2_53(2) {
				ret = match self.labeled_statement() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
			} else if self.jj_2_54(3) {
				ret = match self.assert_statement() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
			} else if self.jj_2_55(3) {
				ret = match self.yield_statement() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
			} else {
				match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
					LBRACE => {
						ret = match self.block() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
					},
					SEMICOLON => {
						ret = match self.empty_statement() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
					},
					ASSERT => {
					},
					BOOLEAN => {
					},
					BYTE => {
					},
					CHAR => {
					},
					DOUBLE => {
					},
					ENUM => {
					},
					FALSE => {
					},
					FLOAT => {
					},
					INT => {
					},
					LONG => {
					},
					NEW => {
					},
					NULL => {
					},
					PERMITS => {
					},
					RECORD => {
					},
					SEALED => {
					},
					SHORT => {
					},
					STRICTFP => {
					},
					SUPER => {
					},
					THIS => {
					},
					TRUE => {
					},
					VOID => {
					},
					YIELD => {
					},
					REQUIRES => {
					},
					TO => {
					},
					WITH => {
					},
					OPEN => {
					},
					OPENS => {
					},
					USES => {
					},
					MODULE => {
					},
					EXPORTS => {
					},
					PROVIDES => {
					},
					TRANSITIVE => {
					},
					WHEN => {
					},
					LONG_LITERAL => {
					},
					INTEGER_LITERAL => {
					},
					FLOATING_POINT_LITERAL => {
					},
					CHARACTER_LITERAL => {
					},
					STRING_LITERAL => {
					},
					TEXT_BLOCK_LITERAL => {
					},
					IDENTIFIER => {
					},
					LPAREN => {
					},
					AT => {
					},
					INCR => {
					},
					DECR => {
					},
					UNNAMED_PLACEHOLDER => {
						ret = match self.statement_expression() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
					},
					SWITCH => {
						ret = match self.switch_statement() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
					},
					IF => {
						ret = match self.if_statement() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
					},
					WHILE => {
						ret = match self.while_statement() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
					},
					DO => {
						ret = match self.do_statement() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
					},
					FOR => {
						ret = match self.for_statement() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
					},
					BREAK => {
						ret = match self.break_statement() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
					},
					CONTINUE => {
						ret = match self.continue_statement() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
					},
					RETURN => {
						ret = match self.return_statement() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
					},
					THROW => {
						ret = match self.throw_statement() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
					},
					SYNCHRONIZED => {
						ret = match self.synchronized_statement() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
					},
					TRY => {
						ret = match self.try_statement() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
					},
					_ => {
						self.jj_la1[140] = self.jj_gen;
						match self.jj_consume_token(-1) {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
						break 'try0 Err(ParseException::new());
					}
				}
			}
			{
				if "" != null {
					return ret;
				}
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<ParseException>(e) => {
				let error_range: TokenRange = self.recover_statement(SEMICOLON, LBRACE, RBRACE, e);
				{
					if "" != null {
						return UnparsableStmt::new(error_range);
					}
				}
			},
			Err(_) => (),
			Ok(_) => (),
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.10
	/// <pre>{@code
	/// AssertStatement:
	/// assert Expression ;
	/// assert Expression : Expression ;
	/// }</pre>
	fn assert_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::assert_stmt::AssertStmt {
		let mut check: Expression;
		let mut msg: Expression = null;
		let mut begin: JavaToken;
		self.jj_consume_token(ASSERT)?;
		begin = self.token();
		check = self.expression()?;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			COLON => {
				self.jj_consume_token(COLON)?;
				msg = self.expression()?;
			},
			_ => {
				self.jj_la1[141] = self.jj_gen;
				;
			}
		}
		self.jj_consume_token(SEMICOLON)?;
		{
			if "" != null {
				return AssertStmt::new(&self.range(begin, &self.token()), check, msg);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// // TODO: Examine more closely.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.7
	/// <pre>{@code
	/// LabeledStatement:
	/// Identifier : Statement
	/// LabeledStatementNoShortIf:
	/// Identifier : StatementNoShortIf
	/// }</pre>
	fn labeled_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::labeled_stmt::LabeledStmt {
		let mut label: SimpleName;
		let mut stmt: Statement;
		let mut begin: JavaToken;
		label = self.simple_name()?;
		begin = self.token();
		self.jj_consume_token(COLON)?;
		stmt = self.statement()?;
		{
			if "" != null {
				return LabeledStmt::new(&self.range(begin, &self.token()), label, stmt);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.2
	/// <pre>{@code
	/// Block:
	/// { [BlockStatements] }
	/// BlockStatements:
	/// BlockStatement {BlockStatement}
	/// BlockStatement:
	/// LocalVariableDeclarationStatement
	/// ClassDeclaration
	/// Statement
	/// }</pre>
	fn block(&mut self) -> crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt {
		let mut stmts: NodeList<Statement> = self.empty_node_list();
		let mut begin: JavaToken;
		self.jj_consume_token(LBRACE)?;
		begin = self.token();
		let r0 = 'try0: {
			stmts = match self.statements() {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			};
			match self.jj_consume_token(RBRACE) {
				Err(e) => break 'try0 Err(e),
				Ok(s) => s,
			};
			{
				if "" != null {
					return BlockStmt::new(&self.range(begin, &self.token()), stmts);
				}
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<ParseException>(e) => {
				self.recover(RBRACE, e);
				let block: BlockStmt = BlockStmt::new(&self.range(begin, &self.token()), NodeList<Statement>::new());
				block.set_parsed(Parsedness::Unparsable);
				{
					if "" != null {
						return block;
					}
				}
			},
			Err(_) => (),
			Ok(_) => (),
		}
		break 'try0 Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Classes inside body statements can only be abstract or final. The semantic checks must check it.
	/// TODO/FIXME: Note that the JLS specifies {@code ClassDeclaration} (thus {@code NormalClassDeclaration} and {@code EnumDeclaration}, but not interface.
	/// TODO/FIXME: Is this a bug in the grammar?
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-Statement
	/// <pre>{@code
	/// Block:
	/// { [BlockStatements] }
	/// BlockStatements:
	/// BlockStatement {BlockStatement}
	/// BlockStatement:
	/// LocalVariableDeclarationStatement
	/// ClassDeclaration
	/// Statement
	/// }</pre>
	/// For Convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.1
	/// <pre>{@code
	/// ClassDeclaration:
	/// NormalClassDeclaration
	/// EnumDeclaration
	/// NormalClassDeclaration:
	/// {ClassModifier} class TypeIdentifier [TypeParameters] [Superclass] [Superinterfaces] ClassBody
	/// }</pre>
	/// For Convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-8.html#jls-8.9
	/// <pre>{@code
	/// EnumDeclaration:
	/// {ClassModifier} enum TypeIdentifier [Superinterfaces] EnumBody
	/// }</pre>
	fn block_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::statement::Statement {
		let mut ret: Statement;
		let mut expr: Expression;
		let mut type_decl: ClassOrInterfaceDeclaration;
		let mut record_declaration: RecordDeclaration;
		let mut modifier: ModifierHolder;
		let r0 = 'try0: {
			if self.jj_2_56(2147483647) {
				// JLS specifies local class. Since java 16 local enum or interface are allowed.
				modifier = match self.modifiers() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
				type_decl = match self.class_or_interface_declaration(modifier) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
				ret = LocalClassDeclarationStmt::new(&self.range(type_decl, &self.token()), type_decl);
			} else if self.jj_2_57(2147483647) {
				modifier = match self.modifiers() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
				record_declaration = match self.record_declaration(modifier) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
				ret = LocalRecordDeclarationStmt::new(&self.range(record_declaration, &self.token()), record_declaration);
			} else if self.jj_2_58(2147483647) {
				ret = match self.yield_statement() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
			} else if self.jj_2_59(2147483647) {
				ret = match self.assert_statement() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
			} else if self.jj_2_60(2147483647) {
				expr = match self.variable_declaration_expression() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
				match self.jj_consume_token(SEMICOLON) {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
				ret = ExpressionStmt::new(&self.range(expr, &self.token()), expr);
			} else if self.jj_2_61(2147483647) {
				ret = match self.explicit_constructor_invocation() {
					Err(e) => break 'try0 Err(e),
					Ok(s) => s,
				};
			} else {
				match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
					ASSERT => {
					},
					BOOLEAN => {
					},
					BREAK => {
					},
					BYTE => {
					},
					CHAR => {
					},
					CONTINUE => {
					},
					DO => {
					},
					DOUBLE => {
					},
					ENUM => {
					},
					FALSE => {
					},
					FLOAT => {
					},
					FOR => {
					},
					IF => {
					},
					INT => {
					},
					LONG => {
					},
					NEW => {
					},
					NULL => {
					},
					PERMITS => {
					},
					RECORD => {
					},
					RETURN => {
					},
					SEALED => {
					},
					SHORT => {
					},
					STRICTFP => {
					},
					SUPER => {
					},
					SWITCH => {
					},
					SYNCHRONIZED => {
					},
					THIS => {
					},
					THROW => {
					},
					TRUE => {
					},
					TRY => {
					},
					VOID => {
					},
					WHILE => {
					},
					YIELD => {
					},
					REQUIRES => {
					},
					TO => {
					},
					WITH => {
					},
					OPEN => {
					},
					OPENS => {
					},
					USES => {
					},
					MODULE => {
					},
					EXPORTS => {
					},
					PROVIDES => {
					},
					TRANSITIVE => {
					},
					WHEN => {
					},
					LONG_LITERAL => {
					},
					INTEGER_LITERAL => {
					},
					FLOATING_POINT_LITERAL => {
					},
					CHARACTER_LITERAL => {
					},
					STRING_LITERAL => {
					},
					TEXT_BLOCK_LITERAL => {
					},
					IDENTIFIER => {
					},
					LPAREN => {
					},
					LBRACE => {
					},
					SEMICOLON => {
					},
					AT => {
					},
					INCR => {
					},
					DECR => {
					},
					UNNAMED_PLACEHOLDER => {
						ret = match self.statement() {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
					},
					_ => {
						self.jj_la1[142] = self.jj_gen;
						match self.jj_consume_token(-1) {
							Err(e) => break 'try0 Err(e),
							Ok(s) => s,
						};
						break 'try0 Err(ParseException::new());
					}
				}
			}
			{
				if "" != null {
					return ret;
				}
			}
			break 'try0 Ok(());
		};
		match r0 {
			Err(e) if java::lang::instance_of::<ParseException>(e) => {
				let error_range: TokenRange = self.recover_statement(SEMICOLON, LBRACE, RBRACE, e);
				{
					if "" != null {
						return UnparsableStmt::new(error_range);
					}
				}
			},
			Err(_) => (),
			Ok(_) => (),
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn variable_declaration_expression(&mut self) -> crate::com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr {
		let mut modifier: ModifierHolder;
		let mut partial_type: Type;
		let variables: NodeList<VariableDeclarator> = NodeList<VariableDeclarator>::new();
		let mut var: VariableDeclarator;
		modifier = self.modifiers()?;
		partial_type = self.r#type(&self.empty_node_list())?;
		var = self.variable_declarator(partial_type)?;
		variables.add(var);
		'label_48: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				COMMA => {
				},
				_ => {
					self.jj_la1[143] = self.jj_gen;
					break 'label_48;
				}
			}
			self.jj_consume_token(COMMA)?;
			var = self.variable_declarator(partial_type)?;
			variables.add(var);
		}
		let begin: JavaToken = self.or_if_invalid(modifier.begin, partial_type);
		{
			if "" != null {
				return VariableDeclarationExpr::new(&self.range(begin, &self.token()), modifier.modifiers, modifier.annotations, variables);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.6
	/// <pre>{@code
	/// EmptyStatement:
	/// ;
	/// }</pre>
	fn empty_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::empty_stmt::EmptyStmt {
		self.jj_consume_token(SEMICOLON)?;
		{
			if "" != null {
				return EmptyStmt::new(&self.token_range());
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.27.2
	/// <pre>{@code
	/// LambdaBody:
	/// Expression
	/// Block
	/// }</pre>
	fn lambda_body(&mut self) -> crate::com::github::javaparser::ast::stmt::statement::Statement {
		let mut expr: Expression;
		let mut n: Statement = null;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			ASSERT => {
			},
			BOOLEAN => {
			},
			BYTE => {
			},
			CHAR => {
			},
			DOUBLE => {
			},
			ENUM => {
			},
			FALSE => {
			},
			FLOAT => {
			},
			INT => {
			},
			LONG => {
			},
			NEW => {
			},
			NULL => {
			},
			PERMITS => {
			},
			RECORD => {
			},
			SEALED => {
			},
			SHORT => {
			},
			STRICTFP => {
			},
			SUPER => {
			},
			SWITCH => {
			},
			THIS => {
			},
			TRUE => {
			},
			VOID => {
			},
			YIELD => {
			},
			REQUIRES => {
			},
			TO => {
			},
			WITH => {
			},
			OPEN => {
			},
			OPENS => {
			},
			USES => {
			},
			MODULE => {
			},
			EXPORTS => {
			},
			PROVIDES => {
			},
			TRANSITIVE => {
			},
			WHEN => {
			},
			LONG_LITERAL => {
			},
			INTEGER_LITERAL => {
			},
			FLOATING_POINT_LITERAL => {
			},
			CHARACTER_LITERAL => {
			},
			STRING_LITERAL => {
			},
			TEXT_BLOCK_LITERAL => {
			},
			IDENTIFIER => {
			},
			LPAREN => {
			},
			AT => {
			},
			BANG => {
			},
			TILDE => {
			},
			INCR => {
			},
			DECR => {
			},
			PLUS => {
			},
			MINUS => {
			},
			UNNAMED_PLACEHOLDER => {
				expr = self.expression()?;
				n = ExpressionStmt::new(&self.range(expr, &self.token()), expr);
			},
			LBRACE => {
				n = self.block()?;
			},
			_ => {
				self.jj_la1[144] = self.jj_gen;
				self.jj_consume_token(-1)?;
				return Err(ParseException::new());
			}
		}
		{
			if "" != null {
				return n;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn statement_expression(&mut self) -> crate::com::github::javaparser::ast::stmt::expression_stmt::ExpressionStmt {
		let mut expr: Expression;
		let mut op: Operator;
		let mut value: Expression;
		let type_args: RangedList<Type> = RangedList<Type>::new(null);
		let lambda_body: Statement;
		if self.jj_2_62(2) {
			expr = self.pre_increment_expression()?;
		} else {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				DECR => {
					expr = self.pre_decrement_expression()?;
				},
				ASSERT => {
				},
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				DOUBLE => {
				},
				ENUM => {
				},
				FALSE => {
				},
				FLOAT => {
				},
				INT => {
				},
				LONG => {
				},
				NEW => {
				},
				NULL => {
				},
				PERMITS => {
				},
				RECORD => {
				},
				SEALED => {
				},
				SHORT => {
				},
				STRICTFP => {
				},
				SUPER => {
				},
				THIS => {
				},
				TRUE => {
				},
				VOID => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				LONG_LITERAL => {
				},
				INTEGER_LITERAL => {
				},
				FLOATING_POINT_LITERAL => {
				},
				CHARACTER_LITERAL => {
				},
				STRING_LITERAL => {
				},
				TEXT_BLOCK_LITERAL => {
				},
				IDENTIFIER => {
				},
				LPAREN => {
				},
				AT => {
				},
				UNNAMED_PLACEHOLDER => {
					expr = self.primary_expression()?;
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						ASSIGN => {
						},
						INCR => {
						},
						DECR => {
						},
						PLUSASSIGN => {
						},
						MINUSASSIGN => {
						},
						STARASSIGN => {
						},
						SLASHASSIGN => {
						},
						ANDASSIGN => {
						},
						ORASSIGN => {
						},
						XORASSIGN => {
						},
						REMASSIGN => {
						},
						LSHIFTASSIGN => {
						},
						RSIGNEDSHIFTASSIGN => {
						},
						RUNSIGNEDSHIFTASSIGN => {
							match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
								INCR => {
									self.jj_consume_token(INCR)?;
									expr = UnaryExpr::new(&self.range(expr, &self.token()), expr, crate::com::github::javaparser::ast::expr::unary_expr::Operator::PostfixIncrement);
								},
								DECR => {
									self.jj_consume_token(DECR)?;
									expr = UnaryExpr::new(&self.range(expr, &self.token()), expr, crate::com::github::javaparser::ast::expr::unary_expr::Operator::PostfixDecrement);
								},
								ASSIGN => {
								},
								PLUSASSIGN => {
								},
								MINUSASSIGN => {
								},
								STARASSIGN => {
								},
								SLASHASSIGN => {
								},
								ANDASSIGN => {
								},
								ORASSIGN => {
								},
								XORASSIGN => {
								},
								REMASSIGN => {
								},
								LSHIFTASSIGN => {
								},
								RSIGNEDSHIFTASSIGN => {
								},
								RUNSIGNEDSHIFTASSIGN => {
									op = self.assignment_operator()?;
									value = self.expression()?;
									expr = AssignExpr::new(&self.range(expr, &self.token()), expr, value, op);
								},
								_ => {
									self.jj_la1[145] = self.jj_gen;
									self.jj_consume_token(-1)?;
									return Err(ParseException::new());
								}
							}
						},
						_ => {
							self.jj_la1[146] = self.jj_gen;
							;
						}
					}
				},
				_ => {
					self.jj_la1[147] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
		}
		self.jj_consume_token(SEMICOLON)?;
		{
			if "" != null {
				return ExpressionStmt::new(&self.range(expr, &self.token()), expr);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Note that the {@code SwitchExpression} and {@code SwitchStatemnt} are similar but different. // TODO: Why/How?
	/// // TODO: Examine more closely.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.11
	/// <pre>{@code
	/// SwitchStatement:
	/// switch ( Expression ) SwitchBlock
	/// }</pre>
	/// For Convenience:
	/// <pre>{@code
	/// SwitchBlock:
	/// { SwitchRule {SwitchRule} }
	/// { {SwitchBlockStatementGroup} {SwitchLabel :} }
	/// SwitchRule:
	/// SwitchLabel -> Expression ;
	/// SwitchLabel -> Block
	/// SwitchLabel -> ThrowStatement
	/// SwitchBlockStatementGroup:
	/// SwitchLabel : {SwitchLabel :} BlockStatements
	/// SwitchLabel:
	/// case CaseConstant {, CaseConstant}
	/// default
	/// CaseConstant:
	/// ConditionalExpression
	/// }</pre>
	fn switch_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::switch_stmt::SwitchStmt {
		let mut selector: Expression;
		let mut entry: SwitchEntry;
		let mut entries: NodeList<SwitchEntry> = self.empty_node_list();
		let mut begin: JavaToken;
		self.jj_consume_token(SWITCH)?;
		begin = self.token();
		self.jj_consume_token(LPAREN)?;
		selector = self.expression()?;
		self.jj_consume_token(RPAREN)?;
		self.jj_consume_token(LBRACE)?;
		'label_49: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				CASE => {
				},
				_DEFAULT => {
				},
				_ => {
					self.jj_la1[148] = self.jj_gen;
					break 'label_49;
				}
			}
			entry = self.switch_entry()?;
			entries = self.add(entries, entry);
		}
		self.jj_consume_token(RBRACE)?;
		{
			if "" != null {
				return SwitchStmt::new(&self.range(begin, &self.token()), selector, entries);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Note that the {@code SwitchExpression} and {@code SwitchStatemnt} are similar but different. // TODO: Why/How?
	/// // TODO: Examine more closely.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-15.html#jls-15.28
	/// <pre>{@code
	/// SwitchExpression:
	/// switch ( Expression ) SwitchBlock
	/// }</pre>
	/// For Convenience:
	/// <pre>{@code
	/// SwitchBlock:
	/// { SwitchRule {SwitchRule} }
	/// { {SwitchBlockStatementGroup} {SwitchLabel :} }
	/// SwitchRule:
	/// SwitchLabel -> Expression ;
	/// SwitchLabel -> Block
	/// SwitchLabel -> ThrowStatement
	/// SwitchBlockStatementGroup:
	/// SwitchLabel : {SwitchLabel :} BlockStatements
	/// SwitchLabel:
	/// case CaseConstant {, CaseConstant}
	/// default
	/// CaseConstant:
	/// ConditionalExpression
	/// }</pre>
	fn switch_expression(&mut self) -> crate::com::github::javaparser::ast::expr::switch_expr::SwitchExpr {
		let mut selector: Expression;
		let mut entry: SwitchEntry;
		let mut entries: NodeList<SwitchEntry> = self.empty_node_list();
		let mut begin: JavaToken;
		self.jj_consume_token(SWITCH)?;
		begin = self.token();
		self.jj_consume_token(LPAREN)?;
		selector = self.expression()?;
		self.jj_consume_token(RPAREN)?;
		self.jj_consume_token(LBRACE)?;
		'label_50: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				CASE => {
				},
				_DEFAULT => {
				},
				_ => {
					self.jj_la1[149] = self.jj_gen;
					break 'label_50;
				}
			}
			entry = self.switch_entry()?;
			entries = self.add(entries, entry);
		}
		self.jj_consume_token(RBRACE)?;
		{
			if "" != null {
				return SwitchExpr::new(&self.range(begin, &self.token()), selector, entries);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Note that the {@code SwitchBlock} (JLS) and {@code SwitchEntry} (JavaParser) are equivlent.
	/// // TODO: Examine more closely.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.11.1
	/// <pre>{@code
	/// SwitchBlock:
	/// { SwitchRule {SwitchRule} }
	/// { {SwitchBlockStatementGroup} {SwitchLabel :} }
	/// SwitchRule:
	/// SwitchLabel -> Expression ;
	/// SwitchLabel -> Block
	/// SwitchLabel -> ThrowStatement
	/// SwitchBlockStatementGroup:
	/// SwitchLabel : {SwitchLabel :} BlockStatements
	/// SwitchLabel:
	/// case CaseConstant {, CaseConstant}
	/// case null [, default]
	/// case CasePattern [Guard]
	/// default
	/// CaseConstant:
	/// ConditionalExpression
	/// CasePattern:
	/// Pattern
	/// Guard:
	/// when Expression
	/// }</pre>
	fn switch_entry(&mut self) -> crate::com::github::javaparser::ast::stmt::switch_entry::SwitchEntry {
		let mut label: Expression = null;
		let mut labels: NodeList<Expression> = self.empty_node_list();
		let mut stmts: NodeList<Statement> = self.empty_node_list();
		let mut begin: JavaToken;
		let mut ret: SwitchEntry;
		let mut stmt: Statement = null;
		let expr: Expression = null;
		let mut is_default: bool = false;
		let mut guard: Expression = null;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			CASE => {
				self.jj_consume_token(CASE)?;
				begin = self.token();
				if self.jj_2_64(3) {
					label = self.null_literal()?;
					labels = self.add(labels, label);
					self.jj_consume_token(COMMA)?;
					self.jj_consume_token(_DEFAULT)?;
					is_default = true;
				} else if self.jj_2_65(2147483647) {
					label = self.pattern_expression()?;
					labels = self.add(labels, label);
					'label_51: while true {
						if self.jj_2_63(2147483647) {} else {
							break 'label_51;
						}
						self.jj_consume_token(COMMA)?;
						label = self.pattern_expression()?;
						labels = self.add(labels, label);
					}
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						WHEN => {
							self.jj_consume_token(WHEN)?;
							guard = self.conditional_expression()?;
						},
						_ => {
							self.jj_la1[150] = self.jj_gen;
							;
						}
					}
				} else {
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						ASSERT => {
						},
						BOOLEAN => {
						},
						BYTE => {
						},
						CHAR => {
						},
						DOUBLE => {
						},
						ENUM => {
						},
						FALSE => {
						},
						FLOAT => {
						},
						INT => {
						},
						LONG => {
						},
						NEW => {
						},
						NULL => {
						},
						PERMITS => {
						},
						RECORD => {
						},
						SEALED => {
						},
						SHORT => {
						},
						STRICTFP => {
						},
						SUPER => {
						},
						SWITCH => {
						},
						THIS => {
						},
						TRUE => {
						},
						VOID => {
						},
						YIELD => {
						},
						REQUIRES => {
						},
						TO => {
						},
						WITH => {
						},
						OPEN => {
						},
						OPENS => {
						},
						USES => {
						},
						MODULE => {
						},
						EXPORTS => {
						},
						PROVIDES => {
						},
						TRANSITIVE => {
						},
						WHEN => {
						},
						LONG_LITERAL => {
						},
						INTEGER_LITERAL => {
						},
						FLOATING_POINT_LITERAL => {
						},
						CHARACTER_LITERAL => {
						},
						STRING_LITERAL => {
						},
						TEXT_BLOCK_LITERAL => {
						},
						IDENTIFIER => {
						},
						LPAREN => {
						},
						AT => {
						},
						BANG => {
						},
						TILDE => {
						},
						INCR => {
						},
						DECR => {
						},
						PLUS => {
						},
						MINUS => {
						},
						UNNAMED_PLACEHOLDER => {
							label = self.conditional_expression()?;
							labels = self.add(labels, label);
							'label_52: while true {
								match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
									COMMA => {
									},
									_ => {
										self.jj_la1[151] = self.jj_gen;
										break 'label_52;
									}
								}
								self.jj_consume_token(COMMA)?;
								label = self.conditional_expression()?;
								labels = self.add(labels, label);
							}
						},
						_ => {
							self.jj_la1[152] = self.jj_gen;
							self.jj_consume_token(-1)?;
							return Err(ParseException::new());
						}
					}
				}
			},
			_DEFAULT => {
				self.jj_consume_token(_DEFAULT)?;
				begin = self.token();
				is_default = true;
			},
			_ => {
				self.jj_la1[153] = self.jj_gen;
				self.jj_consume_token(-1)?;
				return Err(ParseException::new());
			}
		}
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			COLON => {
				self.jj_consume_token(COLON)?;
				stmts = self.statements()?;
				ret = SwitchEntry::new(&self.range(begin, &self.token()), labels, STATEMENT_GROUP, stmts, is_default, guard);
			},
			ARROW => {
				self.jj_consume_token(ARROW)?;
				match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
					ASSERT => {
					},
					BOOLEAN => {
					},
					BYTE => {
					},
					CHAR => {
					},
					DOUBLE => {
					},
					ENUM => {
					},
					FALSE => {
					},
					FLOAT => {
					},
					INT => {
					},
					LONG => {
					},
					NEW => {
					},
					NULL => {
					},
					PERMITS => {
					},
					RECORD => {
					},
					SEALED => {
					},
					SHORT => {
					},
					STRICTFP => {
					},
					SUPER => {
					},
					SWITCH => {
					},
					THIS => {
					},
					TRUE => {
					},
					VOID => {
					},
					YIELD => {
					},
					REQUIRES => {
					},
					TO => {
					},
					WITH => {
					},
					OPEN => {
					},
					OPENS => {
					},
					USES => {
					},
					MODULE => {
					},
					EXPORTS => {
					},
					PROVIDES => {
					},
					TRANSITIVE => {
					},
					WHEN => {
					},
					LONG_LITERAL => {
					},
					INTEGER_LITERAL => {
					},
					FLOATING_POINT_LITERAL => {
					},
					CHARACTER_LITERAL => {
					},
					STRING_LITERAL => {
					},
					TEXT_BLOCK_LITERAL => {
					},
					IDENTIFIER => {
					},
					LPAREN => {
					},
					AT => {
					},
					BANG => {
					},
					TILDE => {
					},
					INCR => {
					},
					DECR => {
					},
					PLUS => {
					},
					MINUS => {
					},
					UNNAMED_PLACEHOLDER => {
						stmt = self.switch_entry_expression()?;
						let r: TokenRange = self.range(begin, &self.token());
						stmts.add(stmt);
						ret = SwitchEntry::new(r, labels, EXPRESSION, stmts, is_default, guard);
					},
					LBRACE => {
						stmt = self.block()?;
						let r: TokenRange = self.range(begin, &self.token());
						stmts.add(stmt);
						ret = SwitchEntry::new(r, labels, BLOCK, stmts, is_default, guard);
					},
					THROW => {
						stmt = self.throw_statement()?;
						let r: TokenRange = self.range(begin, &self.token());
						stmts.add(stmt);
						ret = SwitchEntry::new(r, labels, THROWS_STATEMENT, stmts, is_default, guard);
					},
					_ => {
						self.jj_la1[154] = self.jj_gen;
						self.jj_consume_token(-1)?;
						return Err(ParseException::new());
					}
				}
			},
			_ => {
				self.jj_la1[155] = self.jj_gen;
				self.jj_consume_token(-1)?;
				return Err(ParseException::new());
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// This method provides special handling for the case
	/// <pre>{@code
	/// SwitchRule:
	/// SwitchLabel -> Expression ;
	/// }</pre}
	/// for switch entries in the JLS. The expression in the entry body is
	/// represented as an ExpressionStmt in JavaParser, but the regular
	/// StatementExpression() production cannot be used since that only
	/// supports a subset of expressions while any expression is supported
	/// in the entry body.
	fn switch_entry_expression(&mut self) -> crate::com::github::javaparser::ast::stmt::expression_stmt::ExpressionStmt {
		let mut expr: Expression;
		expr = self.expression()?;
		self.jj_consume_token(SEMICOLON)?;
		let mut r: TokenRange = expr.get_token_range().orElse(null);
		if r != null {
			r = r.with_end(&self.token())?;
		}
		{
			if "" != null {
				return ExpressionStmt::new(r, expr);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.9
	/// <pre>{@code
	/// IfThenStatement:
	/// if ( Expression ) Statement
	/// IfThenElseStatement:
	/// if ( Expression ) StatementNoShortIf else Statement
	/// IfThenElseStatementNoShortIf:
	/// if ( Expression ) StatementNoShortIf else StatementNoShortIf
	/// }</pre>
	fn if_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::if_stmt::IfStmt {
		let mut condition: Expression;
		let mut then_stmt: Statement;
		let mut else_stmt: Statement = null;
		let mut begin: JavaToken;
		self.jj_consume_token(IF)?;
		begin = self.token();
		self.jj_consume_token(LPAREN)?;
		condition = self.expression()?;
		self.jj_consume_token(RPAREN)?;
		then_stmt = self.statement()?;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			ELSE => {
				self.jj_consume_token(ELSE)?;
				else_stmt = self.statement()?;
			},
			_ => {
				self.jj_la1[156] = self.jj_gen;
				;
			}
		}
		{
			if "" != null {
				return IfStmt::new(&self.range(begin, &self.token()), condition, then_stmt, else_stmt);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.12
	/// <pre>{@code
	/// WhileStatement:
	/// while ( Expression ) Statement
	/// WhileStatementNoShortIf:
	/// while ( Expression ) StatementNoShortIf
	/// }</pre>
	fn while_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::while_stmt::WhileStmt {
		let mut condition: Expression;
		let mut body: Statement;
		let mut begin: JavaToken;
		self.jj_consume_token(WHILE)?;
		begin = self.token();
		self.jj_consume_token(LPAREN)?;
		condition = self.expression()?;
		self.jj_consume_token(RPAREN)?;
		body = self.statement()?;
		{
			if "" != null {
				return WhileStmt::new(&self.range(begin, &self.token()), condition, body);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.12
	/// <pre>{@code
	/// DoStatement:
	/// do Statement while ( Expression ) ;
	/// }</pre>
	fn do_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::do_stmt::DoStmt {
		let mut condition: Expression;
		let mut body: Statement;
		let mut begin: JavaToken;
		self.jj_consume_token(DO)?;
		begin = self.token();
		body = self.statement()?;
		self.jj_consume_token(WHILE)?;
		self.jj_consume_token(LPAREN)?;
		condition = self.expression()?;
		self.jj_consume_token(RPAREN)?;
		self.jj_consume_token(SEMICOLON)?;
		{
			if "" != null {
				return DoStmt::new(&self.range(begin, &self.token()), body, condition);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.14
	/// <pre>{@code
	/// ForStatement:
	/// BasicForStatement
	/// EnhancedForStatement
	/// ForStatementNoShortIf:
	/// BasicForStatementNoShortIf
	/// EnhancedForStatementNoShortIf
	/// }</pre>
	fn for_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::statement::Statement {
		let mut var_expr: VariableDeclarationExpr = null;
		let mut expr: Expression = null;
		let mut init: NodeList<Expression> = self.empty_node_list();
		let mut update: NodeList<Expression> = self.empty_node_list();
		let mut body: Statement;
		let mut begin: JavaToken;
		self.jj_consume_token(FOR)?;
		begin = self.token();
		self.jj_consume_token(LPAREN)?;
		if self.jj_2_66(2147483647) {
			var_expr = self.variable_declaration_expression()?;
			self.jj_consume_token(COLON)?;
			expr = self.expression()?;
		} else {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				ABSTRACT => {
				},
				ASSERT => {
				},
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				_DEFAULT => {
				},
				DOUBLE => {
				},
				ENUM => {
				},
				FALSE => {
				},
				FINAL => {
				},
				FLOAT => {
				},
				INT => {
				},
				LONG => {
				},
				NATIVE => {
				},
				NEW => {
				},
				NON_SEALED => {
				},
				NULL => {
				},
				PERMITS => {
				},
				PRIVATE => {
				},
				PROTECTED => {
				},
				PUBLIC => {
				},
				RECORD => {
				},
				SEALED => {
				},
				SHORT => {
				},
				STATIC => {
				},
				STRICTFP => {
				},
				SUPER => {
				},
				SWITCH => {
				},
				SYNCHRONIZED => {
				},
				THIS => {
				},
				TRANSIENT => {
				},
				TRUE => {
				},
				VOID => {
				},
				VOLATILE => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				LONG_LITERAL => {
				},
				INTEGER_LITERAL => {
				},
				FLOATING_POINT_LITERAL => {
				},
				CHARACTER_LITERAL => {
				},
				STRING_LITERAL => {
				},
				TEXT_BLOCK_LITERAL => {
				},
				IDENTIFIER => {
				},
				LPAREN => {
				},
				SEMICOLON => {
				},
				AT => {
				},
				BANG => {
				},
				TILDE => {
				},
				INCR => {
				},
				DECR => {
				},
				PLUS => {
				},
				MINUS => {
				},
				UNNAMED_PLACEHOLDER => {
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						ABSTRACT => {
						},
						ASSERT => {
						},
						BOOLEAN => {
						},
						BYTE => {
						},
						CHAR => {
						},
						_DEFAULT => {
						},
						DOUBLE => {
						},
						ENUM => {
						},
						FALSE => {
						},
						FINAL => {
						},
						FLOAT => {
						},
						INT => {
						},
						LONG => {
						},
						NATIVE => {
						},
						NEW => {
						},
						NON_SEALED => {
						},
						NULL => {
						},
						PERMITS => {
						},
						PRIVATE => {
						},
						PROTECTED => {
						},
						PUBLIC => {
						},
						RECORD => {
						},
						SEALED => {
						},
						SHORT => {
						},
						STATIC => {
						},
						STRICTFP => {
						},
						SUPER => {
						},
						SWITCH => {
						},
						SYNCHRONIZED => {
						},
						THIS => {
						},
						TRANSIENT => {
						},
						TRUE => {
						},
						VOID => {
						},
						VOLATILE => {
						},
						YIELD => {
						},
						REQUIRES => {
						},
						TO => {
						},
						WITH => {
						},
						OPEN => {
						},
						OPENS => {
						},
						USES => {
						},
						MODULE => {
						},
						EXPORTS => {
						},
						PROVIDES => {
						},
						TRANSITIVE => {
						},
						WHEN => {
						},
						LONG_LITERAL => {
						},
						INTEGER_LITERAL => {
						},
						FLOATING_POINT_LITERAL => {
						},
						CHARACTER_LITERAL => {
						},
						STRING_LITERAL => {
						},
						TEXT_BLOCK_LITERAL => {
						},
						IDENTIFIER => {
						},
						LPAREN => {
						},
						AT => {
						},
						BANG => {
						},
						TILDE => {
						},
						INCR => {
						},
						DECR => {
						},
						PLUS => {
						},
						MINUS => {
						},
						UNNAMED_PLACEHOLDER => {
							init = self.for_init()?;
						},
						_ => {
							self.jj_la1[157] = self.jj_gen;
							;
						}
					}
					self.jj_consume_token(SEMICOLON)?;
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						ASSERT => {
						},
						BOOLEAN => {
						},
						BYTE => {
						},
						CHAR => {
						},
						DOUBLE => {
						},
						ENUM => {
						},
						FALSE => {
						},
						FLOAT => {
						},
						INT => {
						},
						LONG => {
						},
						NEW => {
						},
						NULL => {
						},
						PERMITS => {
						},
						RECORD => {
						},
						SEALED => {
						},
						SHORT => {
						},
						STRICTFP => {
						},
						SUPER => {
						},
						SWITCH => {
						},
						THIS => {
						},
						TRUE => {
						},
						VOID => {
						},
						YIELD => {
						},
						REQUIRES => {
						},
						TO => {
						},
						WITH => {
						},
						OPEN => {
						},
						OPENS => {
						},
						USES => {
						},
						MODULE => {
						},
						EXPORTS => {
						},
						PROVIDES => {
						},
						TRANSITIVE => {
						},
						WHEN => {
						},
						LONG_LITERAL => {
						},
						INTEGER_LITERAL => {
						},
						FLOATING_POINT_LITERAL => {
						},
						CHARACTER_LITERAL => {
						},
						STRING_LITERAL => {
						},
						TEXT_BLOCK_LITERAL => {
						},
						IDENTIFIER => {
						},
						LPAREN => {
						},
						AT => {
						},
						BANG => {
						},
						TILDE => {
						},
						INCR => {
						},
						DECR => {
						},
						PLUS => {
						},
						MINUS => {
						},
						UNNAMED_PLACEHOLDER => {
							expr = self.expression()?;
						},
						_ => {
							self.jj_la1[158] = self.jj_gen;
							;
						}
					}
					self.jj_consume_token(SEMICOLON)?;
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						ASSERT => {
						},
						BOOLEAN => {
						},
						BYTE => {
						},
						CHAR => {
						},
						DOUBLE => {
						},
						ENUM => {
						},
						FALSE => {
						},
						FLOAT => {
						},
						INT => {
						},
						LONG => {
						},
						NEW => {
						},
						NULL => {
						},
						PERMITS => {
						},
						RECORD => {
						},
						SEALED => {
						},
						SHORT => {
						},
						STRICTFP => {
						},
						SUPER => {
						},
						SWITCH => {
						},
						THIS => {
						},
						TRUE => {
						},
						VOID => {
						},
						YIELD => {
						},
						REQUIRES => {
						},
						TO => {
						},
						WITH => {
						},
						OPEN => {
						},
						OPENS => {
						},
						USES => {
						},
						MODULE => {
						},
						EXPORTS => {
						},
						PROVIDES => {
						},
						TRANSITIVE => {
						},
						WHEN => {
						},
						LONG_LITERAL => {
						},
						INTEGER_LITERAL => {
						},
						FLOATING_POINT_LITERAL => {
						},
						CHARACTER_LITERAL => {
						},
						STRING_LITERAL => {
						},
						TEXT_BLOCK_LITERAL => {
						},
						IDENTIFIER => {
						},
						LPAREN => {
						},
						AT => {
						},
						BANG => {
						},
						TILDE => {
						},
						INCR => {
						},
						DECR => {
						},
						PLUS => {
						},
						MINUS => {
						},
						UNNAMED_PLACEHOLDER => {
							update = self.for_update()?;
						},
						_ => {
							self.jj_la1[159] = self.jj_gen;
							;
						}
					}
				},
				_ => {
					self.jj_la1[160] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
		}
		self.jj_consume_token(RPAREN)?;
		body = self.statement()?;
		if var_expr != null {
			{
				if "" != null {
					return ForEachStmt::new(&self.range(begin, &self.token()), var_expr, expr, body);
				}
			}
		}
		{
			if "" != null {
				return ForStmt::new(&self.range(begin, &self.token()), init, expr, update, body);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.14
	/// <pre>{@code
	/// BasicForStatement:
	/// for ( [ForInit] ; [Expression] ; [ForUpdate] ) Statement
	/// BasicForStatementNoShortIf:
	/// for ( [ForInit] ; [Expression] ; [ForUpdate] ) StatementNoShortIf
	/// ForInit:
	/// StatementExpressionList
	/// LocalVariableDeclaration
	/// ForUpdate:
	/// StatementExpressionList
	/// StatementExpressionList:
	/// StatementExpression {, StatementExpression}
	/// }</pre>
	fn for_init(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let mut ret: NodeList<Expression>;
		let mut expr: Expression;
		if self.jj_2_67(2147483647) {
			expr = self.variable_declaration_expression()?;
			ret = NodeList<Expression>::new();
			ret.add(expr);
		} else {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				ASSERT => {
				},
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				DOUBLE => {
				},
				ENUM => {
				},
				FALSE => {
				},
				FLOAT => {
				},
				INT => {
				},
				LONG => {
				},
				NEW => {
				},
				NULL => {
				},
				PERMITS => {
				},
				RECORD => {
				},
				SEALED => {
				},
				SHORT => {
				},
				STRICTFP => {
				},
				SUPER => {
				},
				SWITCH => {
				},
				THIS => {
				},
				TRUE => {
				},
				VOID => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				LONG_LITERAL => {
				},
				INTEGER_LITERAL => {
				},
				FLOATING_POINT_LITERAL => {
				},
				CHARACTER_LITERAL => {
				},
				STRING_LITERAL => {
				},
				TEXT_BLOCK_LITERAL => {
				},
				IDENTIFIER => {
				},
				LPAREN => {
				},
				AT => {
				},
				BANG => {
				},
				TILDE => {
				},
				INCR => {
				},
				DECR => {
				},
				PLUS => {
				},
				MINUS => {
				},
				UNNAMED_PLACEHOLDER => {
					ret = self.expression_list()?;
				},
				_ => {
					self.jj_la1[161] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.14
	/// <pre>{@code
	/// BasicForStatement:
	/// for ( [ForInit] ; [Expression] ; [ForUpdate] ) Statement
	/// BasicForStatementNoShortIf:
	/// for ( [ForInit] ; [Expression] ; [ForUpdate] ) StatementNoShortIf
	/// ForInit:
	/// StatementExpressionList
	/// LocalVariableDeclaration
	/// ForUpdate:
	/// StatementExpressionList
	/// StatementExpressionList:
	/// StatementExpression {, StatementExpression}
	/// }</pre>
	fn expression_list(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let ret: NodeList<Expression> = NodeList<Expression>::new();
		let mut expr: Expression;
		expr = self.expression()?;
		ret.add(expr);
		'label_53: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				COMMA => {
				},
				_ => {
					self.jj_la1[162] = self.jj_gen;
					break 'label_53;
				}
			}
			self.jj_consume_token(COMMA)?;
			expr = self.expression()?;
			ret.add(expr);
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.14
	/// <pre>{@code
	/// BasicForStatement:
	/// for ( [ForInit] ; [Expression] ; [ForUpdate] ) Statement
	/// BasicForStatementNoShortIf:
	/// for ( [ForInit] ; [Expression] ; [ForUpdate] ) StatementNoShortIf
	/// ForInit:
	/// StatementExpressionList
	/// LocalVariableDeclaration
	/// ForUpdate:
	/// StatementExpressionList
	/// StatementExpressionList:
	/// StatementExpression {, StatementExpression}
	/// }</pre>
	fn for_update(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let mut ret: NodeList<Expression>;
		ret = self.expression_list()?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.15
	/// <pre>{@code
	/// BreakStatement:
	/// break [Identifier] ;
	/// }</pre>
	fn break_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::break_stmt::BreakStmt {
		let mut label: SimpleName = null;
		let mut begin: JavaToken;
		self.jj_consume_token(BREAK)?;
		begin = self.token();
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			ASSERT => {
			},
			ENUM => {
			},
			PERMITS => {
			},
			RECORD => {
			},
			SEALED => {
			},
			STRICTFP => {
			},
			YIELD => {
			},
			REQUIRES => {
			},
			TO => {
			},
			WITH => {
			},
			OPEN => {
			},
			OPENS => {
			},
			USES => {
			},
			MODULE => {
			},
			EXPORTS => {
			},
			PROVIDES => {
			},
			TRANSITIVE => {
			},
			WHEN => {
			},
			IDENTIFIER => {
			},
			UNNAMED_PLACEHOLDER => {
				label = self.simple_name()?;
			},
			_ => {
				self.jj_la1[163] = self.jj_gen;
				;
			}
		}
		self.jj_consume_token(SEMICOLON)?;
		{
			if "" != null {
				return BreakStmt::new(&self.range(begin, &self.token()), label);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.21
	/// <pre>{@code
	/// YieldStatement:
	/// yield Expression ;
	/// }</pre>
	fn yield_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::yield_stmt::YieldStmt {
		let mut value: Expression;
		let mut begin: JavaToken;
		self.jj_consume_token(YIELD)?;
		begin = self.token();
		value = self.expression()?;
		self.jj_consume_token(SEMICOLON)?;
		{
			if "" != null {
				return YieldStmt::new(&self.range(begin, &self.token()), value);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.16
	/// <pre>{@code
	/// ContinueStatement:
	/// continue [Identifier] ;
	/// }</pre>
	fn continue_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::continue_stmt::ContinueStmt {
		let mut label: SimpleName = null;
		let mut begin: JavaToken;
		self.jj_consume_token(CONTINUE)?;
		begin = self.token();
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			ASSERT => {
			},
			ENUM => {
			},
			PERMITS => {
			},
			RECORD => {
			},
			SEALED => {
			},
			STRICTFP => {
			},
			YIELD => {
			},
			REQUIRES => {
			},
			TO => {
			},
			WITH => {
			},
			OPEN => {
			},
			OPENS => {
			},
			USES => {
			},
			MODULE => {
			},
			EXPORTS => {
			},
			PROVIDES => {
			},
			TRANSITIVE => {
			},
			WHEN => {
			},
			IDENTIFIER => {
			},
			UNNAMED_PLACEHOLDER => {
				label = self.simple_name()?;
			},
			_ => {
				self.jj_la1[164] = self.jj_gen;
				;
			}
		}
		self.jj_consume_token(SEMICOLON)?;
		{
			if "" != null {
				return ContinueStmt::new(&self.range(begin, &self.token()), label);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.17
	/// <pre>{@code
	/// ReturnStatement:
	/// return [Expression] ;
	/// }</pre>
	fn return_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::return_stmt::ReturnStmt {
		let mut expr: Expression = null;
		let mut begin: JavaToken;
		self.jj_consume_token(RETURN)?;
		begin = self.token();
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			ASSERT => {
			},
			BOOLEAN => {
			},
			BYTE => {
			},
			CHAR => {
			},
			DOUBLE => {
			},
			ENUM => {
			},
			FALSE => {
			},
			FLOAT => {
			},
			INT => {
			},
			LONG => {
			},
			NEW => {
			},
			NULL => {
			},
			PERMITS => {
			},
			RECORD => {
			},
			SEALED => {
			},
			SHORT => {
			},
			STRICTFP => {
			},
			SUPER => {
			},
			SWITCH => {
			},
			THIS => {
			},
			TRUE => {
			},
			VOID => {
			},
			YIELD => {
			},
			REQUIRES => {
			},
			TO => {
			},
			WITH => {
			},
			OPEN => {
			},
			OPENS => {
			},
			USES => {
			},
			MODULE => {
			},
			EXPORTS => {
			},
			PROVIDES => {
			},
			TRANSITIVE => {
			},
			WHEN => {
			},
			LONG_LITERAL => {
			},
			INTEGER_LITERAL => {
			},
			FLOATING_POINT_LITERAL => {
			},
			CHARACTER_LITERAL => {
			},
			STRING_LITERAL => {
			},
			TEXT_BLOCK_LITERAL => {
			},
			IDENTIFIER => {
			},
			LPAREN => {
			},
			AT => {
			},
			BANG => {
			},
			TILDE => {
			},
			INCR => {
			},
			DECR => {
			},
			PLUS => {
			},
			MINUS => {
			},
			UNNAMED_PLACEHOLDER => {
				expr = self.expression()?;
			},
			_ => {
				self.jj_la1[165] = self.jj_gen;
				;
			}
		}
		self.jj_consume_token(SEMICOLON)?;
		{
			if "" != null {
				return ReturnStmt::new(&self.range(begin, &self.token()), expr);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.18
	/// <pre>{@code
	/// ThrowStatement:
	/// throw Expression ;
	/// }</pre>
	fn throw_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::throw_stmt::ThrowStmt {
		let mut expr: Expression;
		let mut begin: JavaToken;
		self.jj_consume_token(THROW)?;
		begin = self.token();
		expr = self.expression()?;
		self.jj_consume_token(SEMICOLON)?;
		{
			if "" != null {
				return ThrowStmt::new(&self.range(begin, &self.token()), expr);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.19
	/// <pre>{@code
	/// SynchronizedStatement:
	/// synchronized ( Expression ) Block
	/// }</pre>
	fn synchronized_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::synchronized_stmt::SynchronizedStmt {
		let mut expr: Expression;
		let mut body: BlockStmt;
		let mut begin: JavaToken;
		self.jj_consume_token(SYNCHRONIZED)?;
		begin = self.token();
		self.jj_consume_token(LPAREN)?;
		expr = self.expression()?;
		self.jj_consume_token(RPAREN)?;
		body = self.block()?;
		{
			if "" != null {
				return SynchronizedStmt::new(&self.range(begin, &self.token()), expr, body);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// // TODO: Examine more closely.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.20
	/// <pre>{@code
	/// TryStatement:
	/// try Block Catches
	/// try Block [Catches] Finally
	/// TryWithResourcesStatement
	/// Catches:
	/// CatchClause {CatchClause}
	/// CatchClause:
	/// catch ( CatchFormalParameter ) Block
	/// CatchFormalParameter:
	/// {VariableModifier} CatchType VariableDeclaratorId
	/// CatchType:
	/// UnannClassType {| ClassType}
	/// Finally:
	/// finally Block
	/// }<pre>
	/// For Convenience:
	/// <pre>{@code
	/// VariableModifier:
	/// Annotation
	/// final
	/// VariableDeclaratorId:
	/// Identifier [Dims]
	/// Dims:
	/// {Annotation} [ ] {{Annotation} [ ]}
	/// }<pre>
	fn try_statement(&mut self) -> crate::com::github::javaparser::ast::stmt::try_stmt::TryStmt {
		let mut resources: NodeList<Expression> = self.empty_node_list();
		let mut try_block: BlockStmt;
		let mut finally_block: BlockStmt = null;
		let mut catchs: NodeList<CatchClause> = self.empty_node_list();
		let mut catch_block: BlockStmt;
		let mut except_modifier: ModifierHolder;
		let mut exception_type: ReferenceType;
		let mut exception_types: NodeList<ReferenceType> = self.empty_node_list();
		let mut except_id: Pair<SimpleName, List>;
		let mut begin: JavaToken;
		let mut catch_begin: JavaToken;
		let mut types_begin: JavaToken;
		let mut param_end: JavaToken;
		let mut r#type: Type;
		self.jj_consume_token(TRY)?;
		begin = self.token();
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			LPAREN => {
				resources = self.resource_specification()?;
			},
			_ => {
				self.jj_la1[166] = self.jj_gen;
				;
			}
		}
		try_block = self.block()?;
		'label_54: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				CATCH => {
				},
				_ => {
					self.jj_la1[167] = self.jj_gen;
					break 'label_54;
				}
			}
			self.jj_consume_token(CATCH)?;
			catch_begin = self.token();
			self.jj_consume_token(LPAREN)?;
			except_modifier = self.modifiers()?;
			types_begin = except_modifier.begin;
			exception_type = self.reference_type(&self.empty_node_list())?;
			exception_types.add(exception_type);
			types_begin = self.or_if_invalid(types_begin, &self.token());
			'label_55: while true {
				match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
					BIT_OR => {
					},
					_ => {
						self.jj_la1[168] = self.jj_gen;
						break 'label_55;
					}
				}
				self.jj_consume_token(BIT_OR)?;
				exception_type = self.annotated_reference_type()?;
				exception_types.add(exception_type);
			}
			except_id = self.variable_declarator_id()?;
			param_end = self.token();
			self.jj_consume_token(RPAREN)?;
			catch_block = self.block()?;
			if exception_types.size() > 1 {
				r#type = UnionType::new(&self.range(&exception_types.get(0), &exception_types.get(exception_types.size() - 1)), exception_types);
			} else {
				r#type = exception_types.get(0) as Type;
			}
			let catch_type: Parameter = Parameter::new(&self.range(types_begin, param_end), except_modifier.modifiers, except_modifier.annotations, r#type, false, &self.empty_node_list(), except_id.a);
			catchs = self.add(catchs, CatchClause::new(&self.range(catch_begin, &self.token()), catch_type, catch_block));
			exception_types = self.empty_node_list();
		}
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			FINALLY => {
				self.jj_consume_token(FINALLY)?;
				finally_block = self.block()?;
			},
			_ => {
				self.jj_la1[169] = self.jj_gen;
				;
			}
		}
		{
			if "" != null {
				return TryStmt::new(&self.range(begin, &self.token()), resources, try_block, catchs, finally_block);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.20.3
	/// <pre>{@code
	/// TryWithResourcesStatement:
	/// try ResourceSpecification Block [Catches] [Finally]
	/// ResourceSpecification:
	/// ( ResourceList [;] )
	/// ResourceList:
	/// Resource {; Resource}
	/// Resource:
	/// {VariableModifier} LocalVariableType Identifier = Expression
	/// VariableAccess
	/// VariableAccess:
	/// ExpressionName
	/// FieldAccess
	/// }<pre>
	/// For Convenience:
	/// <pre>{@code
	/// VariableModifier:
	/// Annotation
	/// final
	/// LocalVariableType:
	/// UnannType
	/// var
	/// }<pre>
	fn resource_specification(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let mut variables: NodeList<Expression>;
		self.jj_consume_token(LPAREN)?;
		variables = self.resources()?;
		if self.jj_2_68(2) {
			self.jj_consume_token(SEMICOLON)?;
		} else {
			;
		}
		self.jj_consume_token(RPAREN)?;
		{
			if "" != null {
				return variables;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.20.3
	/// <pre>{@code
	/// ResourceList:
	/// Resource {; Resource}
	/// Resource:
	/// {VariableModifier} LocalVariableType Identifier = Expression
	/// VariableAccess
	/// VariableAccess:
	/// ExpressionName
	/// FieldAccess
	/// }<pre>
	/// For Convenience:
	/// <pre>{@code
	/// VariableModifier:
	/// Annotation
	/// final
	/// LocalVariableType:
	/// UnannType
	/// var
	/// }<pre>
	fn resources(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let expressions: NodeList<Expression> = NodeList<Expression>::new();
		let mut expr: Expression;
		expr = self.resource()?;
		expressions.add(expr);
		'label_56: while true {
			if self.jj_2_69(2) {} else {
				break 'label_56;
			}
			self.jj_consume_token(SEMICOLON)?;
			expr = self.resource()?;
			expressions.add(expr);
		}
		{
			if "" != null {
				return expressions;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// // TODO: Examine more closely.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-14.html#jls-14.20.3
	/// <pre>{@code
	/// Resource:
	/// {VariableModifier} LocalVariableType Identifier = Expression
	/// VariableAccess
	/// VariableAccess:
	/// ExpressionName
	/// FieldAccess
	/// }<pre>
	/// For Convenience:
	/// <pre>{@code
	/// VariableModifier:
	/// Annotation
	/// final
	/// LocalVariableType:
	/// UnannType
	/// var
	/// }<pre>
	fn resource(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut expr: Expression;
		if self.jj_2_70(2147483647) {
			/* this is a bit more lenient than we need to be, e.g. allowing access modifiers like private*/ 
			expr = self.variable_declaration_expression()?;
		} else {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				ASSERT => {
				},
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				DOUBLE => {
				},
				ENUM => {
				},
				FALSE => {
				},
				FLOAT => {
				},
				INT => {
				},
				LONG => {
				},
				NEW => {
				},
				NULL => {
				},
				PERMITS => {
				},
				RECORD => {
				},
				SEALED => {
				},
				SHORT => {
				},
				STRICTFP => {
				},
				SUPER => {
				},
				THIS => {
				},
				TRUE => {
				},
				VOID => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				LONG_LITERAL => {
				},
				INTEGER_LITERAL => {
				},
				FLOATING_POINT_LITERAL => {
				},
				CHARACTER_LITERAL => {
				},
				STRING_LITERAL => {
				},
				TEXT_BLOCK_LITERAL => {
				},
				IDENTIFIER => {
				},
				LPAREN => {
				},
				AT => {
				},
				UNNAMED_PLACEHOLDER => {
					expr = self.primary_expression()?;
				},
				_ => {
					self.jj_la1[170] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
		}
		{
			if "" != null {
				return expr;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/* We use productions to match >>>, >> and > so that we can keep the
	 * type declaration syntax with generics clean
	 */
	fn r_u_n_s_i_g_n_e_d_s_h_i_f_t(&mut self) /* thrown(com.github.javaparser.ParseException) */ {
		if self.get_token(1).kind == GT && self.get_token(1).realKind == RUNSIGNEDSHIFT {} else {
			self.jj_consume_token(-1)?;
			return Err(ParseException::new());
		}
		self.jj_consume_token(GT)?;
		self.jj_consume_token(GT)?;
		self.jj_consume_token(GT)?;
	}
	fn r_s_i_g_n_e_d_s_h_i_f_t(&mut self) /* thrown(com.github.javaparser.ParseException) */ {
		if self.get_token(1).kind == GT && self.get_token(1).realKind == RSIGNEDSHIFT {} else {
			self.jj_consume_token(-1)?;
			return Err(ParseException::new());
		}
		self.jj_consume_token(GT)?;
		self.jj_consume_token(GT)?;
	}
	/*  ANNOTATION SYNTAX - Annotation syntax follows. */
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.7
	/// <pre>{@code
	/// Annotation:
	/// NormalAnnotation
	/// MarkerAnnotation
	/// SingleElementAnnotation
	/// }<pre>
	fn annotations(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let mut annotations: NodeList<AnnotationExpr> = NodeList<AnnotationExpr>::new();
		let mut annotation: AnnotationExpr;
		'label_57: while true {
			if self.jj_2_71(2147483647) {} else {
				break 'label_57;
			}
			annotation = self.annotation()?;
			annotations = self.add(annotations, annotation);
		}
		{
			if "" != null {
				return annotations;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.7
	/// <pre>{@code
	/// Annotation:
	/// NormalAnnotation
	/// MarkerAnnotation
	/// SingleElementAnnotation
	/// }<pre>
	/// For Convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.7.1
	/// <pre>{@code
	/// NormalAnnotation:
	/// @ TypeName ( [ElementValuePairList] )
	/// ElementValuePairList:
	/// ElementValuePair {, ElementValuePair}
	/// ElementValuePair:
	/// Identifier = ElementValue
	/// ElementValue:
	/// ConditionalExpression
	/// ElementValueArrayInitializer
	/// Annotation
	/// ElementValueArrayInitializer:
	/// { [ElementValueList] [,] }
	/// ElementValueList:
	/// ElementValue {, ElementValue}
	/// }<pre>
	/// For Convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.7.2
	/// <blockquote>
	/// It [The marker annotation] is shorthand for the normal annotation:
	/// {@code @TypeName()}
	/// </blockquote>
	/// <pre>{@code
	/// MarkerAnnotation:
	/// @ TypeName
	/// }<pre>
	/// For Convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.7.3
	/// <blockquote>
	/// It [The single element annotation] is shorthand for the normal annotation:
	/// {@code @TypeName(value = ElementValue)}
	/// </blockquote>
	/// <pre>{@code
	/// SingleElementAnnotation:
	/// @ TypeName ( ElementValue )
	/// }<pre>
	fn annotation(&mut self) -> crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr {
		let mut ret: AnnotationExpr;
		let mut name: Name;
		let mut pairs: NodeList<MemberValuePair> = self.empty_node_list();
		let mut begin: JavaToken;
		let mut member_val: Expression;
		self.jj_consume_token(AT)?;
		begin = self.token();
		name = self.name()?;
		if self.jj_2_72(2147483647) {
			self.jj_consume_token(LPAREN)?;
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				ASSERT => {
				},
				ENUM => {
				},
				PERMITS => {
				},
				RECORD => {
				},
				SEALED => {
				},
				STRICTFP => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				IDENTIFIER => {
				},
				UNNAMED_PLACEHOLDER => {
					pairs = self.member_value_pairs()?;
				},
				_ => {
					self.jj_la1[171] = self.jj_gen;
					;
				}
			}
			self.jj_consume_token(RPAREN)?;
			ret = NormalAnnotationExpr::new(&self.range(begin, &self.token()), name, pairs);
		} else if self.jj_2_73(2147483647) {
			self.jj_consume_token(LPAREN)?;
			member_val = self.member_value()?;
			self.jj_consume_token(RPAREN)?;
			ret = SingleMemberAnnotationExpr::new(&self.range(begin, &self.token()), name, member_val);
		} else {
			ret = MarkerAnnotationExpr::new(&self.range(begin, &self.token()), name);
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Note that {@code MemberValuePairs} (JavaParser) is synonymous with {@code ElementValuePairList} (JLS)
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.7.1
	/// <pre>{@code
	/// NormalAnnotation:
	/// @ TypeName ( [ElementValuePairList] )
	/// ElementValuePairList:
	/// ElementValuePair {, ElementValuePair}
	/// ElementValuePair:
	/// Identifier = ElementValue
	/// }<pre>
	fn member_value_pairs(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let ret: NodeList<MemberValuePair> = NodeList<MemberValuePair>::new();
		let mut pair: MemberValuePair;
		pair = self.member_value_pair()?;
		ret.add(pair);
		'label_58: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				COMMA => {
				},
				_ => {
					self.jj_la1[172] = self.jj_gen;
					break 'label_58;
				}
			}
			self.jj_consume_token(COMMA)?;
			pair = self.member_value_pair()?;
			ret.add(pair);
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Note that {@code MemberValuePair} (JavaParser) is synonymous with {@code ElementValuePair} (JLS)
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.7.1
	/// <pre>{@code
	/// ElementValuePair:
	/// Identifier = ElementValue
	/// ElementValue:
	/// ConditionalExpression
	/// ElementValueArrayInitializer
	/// Annotation
	/// ElementValueArrayInitializer:
	/// { [ElementValueList] [,] }
	/// ElementValueList:
	/// ElementValue {, ElementValue}
	/// }<pre>
	fn member_value_pair(&mut self) -> crate::com::github::javaparser::ast::expr::member_value_pair::MemberValuePair {
		let mut name: SimpleName;
		let mut value: Expression;
		let mut begin: JavaToken;
		name = self.simple_name()?;
		begin = self.token();
		self.jj_consume_token(ASSIGN)?;
		value = self.member_value()?;
		{
			if "" != null {
				return MemberValuePair::new(&self.range(begin, &self.token()), name, value);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Note that {@code MemberValue} (JavaParser) is synonymous with {@code ElementValue} (JLS)
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.7.1
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-ElementValue
	/// <pre>{@code
	/// ElementValue:
	/// ConditionalExpression
	/// ElementValueArrayInitializer
	/// Annotation
	/// ElementValueArrayInitializer:
	/// { [ElementValueList] [,] }
	/// ElementValueList:
	/// ElementValue {, ElementValue}
	/// }<pre>
	fn member_value(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		if self.jj_2_74(2147483647) {
			ret = self.annotation()?;
		} else {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				LBRACE => {
					ret = self.member_value_array_initializer()?;
				},
				ASSERT => {
				},
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				DOUBLE => {
				},
				ENUM => {
				},
				FALSE => {
				},
				FLOAT => {
				},
				INT => {
				},
				LONG => {
				},
				NEW => {
				},
				NULL => {
				},
				PERMITS => {
				},
				RECORD => {
				},
				SEALED => {
				},
				SHORT => {
				},
				STRICTFP => {
				},
				SUPER => {
				},
				SWITCH => {
				},
				THIS => {
				},
				TRUE => {
				},
				VOID => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				LONG_LITERAL => {
				},
				INTEGER_LITERAL => {
				},
				FLOATING_POINT_LITERAL => {
				},
				CHARACTER_LITERAL => {
				},
				STRING_LITERAL => {
				},
				TEXT_BLOCK_LITERAL => {
				},
				IDENTIFIER => {
				},
				LPAREN => {
				},
				AT => {
				},
				BANG => {
				},
				TILDE => {
				},
				INCR => {
				},
				DECR => {
				},
				PLUS => {
				},
				MINUS => {
				},
				UNNAMED_PLACEHOLDER => {
					ret = self.conditional_expression()?;
				},
				_ => {
					self.jj_la1[173] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Note that {@code MemberValueArrayInitializer} (JavaParser) is synonymous with {@code ElementValueArrayInitializer} (JLS)
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.7.1
	/// <pre>{@code
	/// ElementValueArrayInitializer:
	/// { [ElementValueList] [,] }
	/// ElementValueList:
	/// ElementValue {, ElementValue}
	/// }<pre>
	fn member_value_array_initializer(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let ret: NodeList<Expression> = self.empty_node_list();
		let mut member: Expression;
		let mut begin: JavaToken;
		self.jj_consume_token(LBRACE)?;
		begin = self.token();
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			ASSERT => {
			},
			BOOLEAN => {
			},
			BYTE => {
			},
			CHAR => {
			},
			DOUBLE => {
			},
			ENUM => {
			},
			FALSE => {
			},
			FLOAT => {
			},
			INT => {
			},
			LONG => {
			},
			NEW => {
			},
			NULL => {
			},
			PERMITS => {
			},
			RECORD => {
			},
			SEALED => {
			},
			SHORT => {
			},
			STRICTFP => {
			},
			SUPER => {
			},
			SWITCH => {
			},
			THIS => {
			},
			TRUE => {
			},
			VOID => {
			},
			YIELD => {
			},
			REQUIRES => {
			},
			TO => {
			},
			WITH => {
			},
			OPEN => {
			},
			OPENS => {
			},
			USES => {
			},
			MODULE => {
			},
			EXPORTS => {
			},
			PROVIDES => {
			},
			TRANSITIVE => {
			},
			WHEN => {
			},
			LONG_LITERAL => {
			},
			INTEGER_LITERAL => {
			},
			FLOATING_POINT_LITERAL => {
			},
			CHARACTER_LITERAL => {
			},
			STRING_LITERAL => {
			},
			TEXT_BLOCK_LITERAL => {
			},
			IDENTIFIER => {
			},
			LPAREN => {
			},
			LBRACE => {
			},
			AT => {
			},
			BANG => {
			},
			TILDE => {
			},
			INCR => {
			},
			DECR => {
			},
			PLUS => {
			},
			MINUS => {
			},
			UNNAMED_PLACEHOLDER => {
				member = self.member_value()?;
				ret.add(member);
				'label_59: while true {
					if self.jj_2_75(2) {} else {
						break 'label_59;
					}
					self.jj_consume_token(COMMA)?;
					member = self.member_value()?;
					ret.add(member);
				}
			},
			_ => {
				self.jj_la1[174] = self.jj_gen;
				;
			}
		}
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			COMMA => {
				self.jj_consume_token(COMMA)?;
			},
			_ => {
				self.jj_la1[175] = self.jj_gen;
				;
			}
		}
		self.jj_consume_token(RBRACE)?;
		{
			if "" != null {
				return ArrayInitializerExpr::new(&self.range(begin, &self.token()), ret);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/* ANNOTATION TYPES */
	/// <blockquote>
	/// An annotation type declaration specifies a new annotation type, a special kind of interface type.
	/// To distinguish an annotation type declaration from a normal interface declaration, the keyword interface is preceded by an at-sign (@).
	/// </blockquote>
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.6
	/// <pre>{@code
	/// AnnotationTypeDeclaration:
	/// {InterfaceModifier} @ interface TypeIdentifier AnnotationTypeBody
	/// }<pre>
	fn annotation_type_declaration(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::body::annotation_declaration::AnnotationDeclaration {
		let mut name: SimpleName;
		let mut members: NodeList<BodyDeclaration<?>> = self.empty_node_list();
		let mut begin: JavaToken = modifier.begin;
		self.jj_consume_token(AT)?;
		begin = self.or_if_invalid(begin, &self.token());
		self.jj_consume_token(INTERFACE)?;
		name = self.simple_name()?;
		members = self.annotation_type_body()?;
		{
			if "" != null {
				return AnnotationDeclaration::new(&self.range(begin, &self.token()), modifier.modifiers, modifier.annotations, name, members);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.6.1
	/// <pre>{@code
	/// AnnotationTypeBody:
	/// { {AnnotationTypeMemberDeclaration} }
	/// AnnotationTypeMemberDeclaration:
	/// AnnotationTypeElementDeclaration
	/// ConstantDeclaration
	/// ClassDeclaration
	/// InterfaceDeclaration
	/// ;
	/// }<pre>
	fn annotation_type_body(&mut self) -> crate::com::github::javaparser::ast::node_list::NodeList {
		let mut ret: NodeList<BodyDeclaration<?>> = self.empty_node_list();
		let mut member: BodyDeclaration;
		self.jj_consume_token(LBRACE)?;
		'label_60: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				ABSTRACT => {
				},
				ASSERT => {
				},
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				CLASS => {
				},
				_DEFAULT => {
				},
				DOUBLE => {
				},
				ENUM => {
				},
				FINAL => {
				},
				FLOAT => {
				},
				INT => {
				},
				INTERFACE => {
				},
				LONG => {
				},
				NATIVE => {
				},
				NON_SEALED => {
				},
				PERMITS => {
				},
				PRIVATE => {
				},
				PROTECTED => {
				},
				PUBLIC => {
				},
				RECORD => {
				},
				SEALED => {
				},
				SHORT => {
				},
				STATIC => {
				},
				STRICTFP => {
				},
				SYNCHRONIZED => {
				},
				TRANSIENT => {
				},
				VOLATILE => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				IDENTIFIER => {
				},
				SEMICOLON => {
				},
				AT => {
				},
				UNNAMED_PLACEHOLDER => {
				},
				_ => {
					self.jj_la1[176] = self.jj_gen;
					break 'label_60;
				}
			}
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				ABSTRACT => {
				},
				ASSERT => {
				},
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				CLASS => {
				},
				_DEFAULT => {
				},
				DOUBLE => {
				},
				ENUM => {
				},
				FINAL => {
				},
				FLOAT => {
				},
				INT => {
				},
				INTERFACE => {
				},
				LONG => {
				},
				NATIVE => {
				},
				NON_SEALED => {
				},
				PERMITS => {
				},
				PRIVATE => {
				},
				PROTECTED => {
				},
				PUBLIC => {
				},
				RECORD => {
				},
				SEALED => {
				},
				SHORT => {
				},
				STATIC => {
				},
				STRICTFP => {
				},
				SYNCHRONIZED => {
				},
				TRANSIENT => {
				},
				VOLATILE => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				IDENTIFIER => {
				},
				AT => {
				},
				UNNAMED_PLACEHOLDER => {
					member = self.annotation_body_declaration()?;
					ret = self.add_when_not_null(ret, member);
				},
				SEMICOLON => {
					self.jj_consume_token(SEMICOLON)?;
				},
				_ => {
					self.jj_la1[177] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
		}
		self.jj_consume_token(RBRACE)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Note that {@code AnnotationTypeMemberDeclaration} (JLS) and {@code AnnotationBodyDeclaration} (JavaParser) are synonymous.
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.6.1
	/// <pre>{@code
	/// AnnotationTypeBody:
	/// { {AnnotationTypeMemberDeclaration} }
	/// AnnotationTypeMemberDeclaration:
	/// AnnotationTypeElementDeclaration
	/// ConstantDeclaration
	/// ClassDeclaration
	/// InterfaceDeclaration
	/// ;
	/// AnnotationTypeElementDeclaration:
	/// {AnnotationTypeElementModifier} UnannType Identifier ( ) [Dims] [DefaultValue] ;
	/// AnnotationTypeElementModifier:
	/// (one of)
	/// Annotation public
	/// abstract
	/// ClassDeclaration:
	/// NormalClassDeclaration
	/// EnumDeclaration
	/// RecordDeclaration
	/// }<pre>
	/// For Convenience:
	/// <pre>{@code
	/// Dims:
	/// {Annotation} [ ] {{Annotation} [ ]}
	/// }<pre>
	fn annotation_body_declaration(&mut self) -> crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration {
		let mut modifier: ModifierHolder;
		let mut ret: BodyDeclaration;
		modifier = self.modifiers()?;
		if self.jj_2_76(2147483647) {
			ret = self.record_declaration(modifier)?;
		} else if self.jj_2_77(2147483647) {
			ret = self.annotation_type_member_declaration(modifier)?;
		} else {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				CLASS => {
				},
				INTERFACE => {
					ret = self.class_or_interface_declaration(modifier)?;
				},
				_ => {
					self.jj_la1[178] = self.jj_gen;
					if self.jj_2_78(2147483647) {
						ret = self.enum_declaration(modifier)?;
					} else {
						match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
							AT => {
								ret = self.annotation_type_declaration(modifier)?;
							},
							ASSERT => {
							},
							BOOLEAN => {
							},
							BYTE => {
							},
							CHAR => {
							},
							DOUBLE => {
							},
							ENUM => {
							},
							FLOAT => {
							},
							INT => {
							},
							LONG => {
							},
							PERMITS => {
							},
							RECORD => {
							},
							SEALED => {
							},
							SHORT => {
							},
							STRICTFP => {
							},
							YIELD => {
							},
							REQUIRES => {
							},
							TO => {
							},
							WITH => {
							},
							OPEN => {
							},
							OPENS => {
							},
							USES => {
							},
							MODULE => {
							},
							EXPORTS => {
							},
							PROVIDES => {
							},
							TRANSITIVE => {
							},
							WHEN => {
							},
							IDENTIFIER => {
							},
							UNNAMED_PLACEHOLDER => {
								ret = self.field_declaration(modifier)?;
							},
							_ => {
								self.jj_la1[179] = self.jj_gen;
								self.jj_consume_token(-1)?;
								return Err(ParseException::new());
							}
						}
					}
				}
			}
		}
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// Note that {@code AnnotationTypeElementDeclaration} (JLS) and {@code AnnotationTypeMemberDeclaration} (JavaParser) are synonymous.
	/// // TODO/FIXME: Consider missing `[Dims] (present in the JLS, but not the JavaParser grammar)
	/// // TODO/FIXME: {AnnotationTypeElementModifier} UnannType Identifier ( ) [Dims] [DefaultValue] ;
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.6.1
	/// <pre>{@code
	/// AnnotationTypeElementDeclaration:
	/// {AnnotationTypeElementModifier} UnannType Identifier ( ) [Dims] [DefaultValue] ;
	/// AnnotationTypeElementModifier:
	/// (one of)
	/// Annotation public
	/// abstract
	/// }<pre>
	/// For Convenience:
	/// <pre>{@code
	/// Dims:
	/// {Annotation} [ ] {{Annotation} [ ]}
	/// }<pre>
	fn annotation_type_member_declaration(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::body::annotation_member_declaration::AnnotationMemberDeclaration {
		let mut r#type: Type;
		let mut name: SimpleName;
		let mut default_val: Expression = null;
		// TODO/FIXME: Consider missing `[Dims] (present in the JLS, but not the JavaParser grammar)
		// TODO/FIXME: {AnnotationTypeElementModifier} UnannType Identifier ( ) [Dims] [DefaultValue] ;
		r#type = self.r#type(&self.empty_node_list())?;
		name = self.simple_name()?;
		self.jj_consume_token(LPAREN)?;
		self.jj_consume_token(RPAREN)?;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			_DEFAULT => {
				default_val = self.default_value()?;
			},
			_ => {
				self.jj_la1[180] = self.jj_gen;
				;
			}
		}
		self.jj_consume_token(SEMICOLON)?;
		let begin: JavaToken = self.or_if_invalid(modifier.begin, r#type);
		{
			if "" != null {
				return AnnotationMemberDeclaration::new(&self.range(begin, &self.token()), modifier.modifiers, modifier.annotations, r#type, name, default_val);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.6.2
	/// <pre>{@code
	/// DefaultValue:
	/// default ElementValue
	/// }<pre>
	/// For Convenience:
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-9.7.1
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-9.html#jls-ElementValue
	/// <pre>{@code
	/// ElementValue:
	/// ConditionalExpression
	/// ElementValueArrayInitializer
	/// Annotation
	/// ElementValueArrayInitializer:
	/// { [ElementValueList] [,] }
	/// ElementValueList:
	/// ElementValue {, ElementValue}
	/// }<pre>
	fn default_value(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		self.jj_consume_token(_DEFAULT)?;
		ret = self.member_value()?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/* MODULES - Module syntax follows */
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-7.html#jls-ModuleDirective
	/// <pre>{@code
	/// ModuleDirective:
	/// requires {RequiresModifier} ModuleName ;
	/// exports PackageName [to ModuleName {, ModuleName}] ;
	/// opens PackageName [to ModuleName {, ModuleName}] ;
	/// uses TypeName ;
	/// provides TypeName with TypeName {, TypeName} ;
	/// RequiresModifier:
	/// (one of)
	/// transitive static
	/// }<pre>
	fn module_directive(&mut self) -> crate::com::github::javaparser::ast::modules::module_directive::ModuleDirective {
		let mut modifiers: ModifierHolder;
		let mut name: Name;
		let mut tmp_name: Name;
		let names: NodeList<Name> = self.empty_node_list();
		let mut begin: JavaToken;
		let mut directive: ModuleDirective;
		let mut transitive_exceptional_token: JavaToken;
		if self.jj_2_79(2147483647) {
			self.jj_consume_token(REQUIRES)?;
			begin = self.token();
			self.jj_consume_token(TRANSITIVE)?;
			transitive_exceptional_token = self.token();
			self.set_token_kind(IDENTIFIER);
			self.jj_consume_token(SEMICOLON)?;
			directive = ModuleRequiresDirective::new(&self.range(begin, &self.token()), NodeList<Modifier>::new(), Name::new(&self.range(transitive_exceptional_token, transitive_exceptional_token), null, &transitive_exceptional_token.get_text()));
		} else {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				REQUIRES => {
					self.jj_consume_token(REQUIRES)?;
					begin = self.token();
					modifiers = self.modifiers()?;
					name = self.name()?;
					self.jj_consume_token(SEMICOLON)?;
					directive = ModuleRequiresDirective::new(&self.range(begin, &self.token()), modifiers.modifiers, name);
				},
				EXPORTS => {
					self.jj_consume_token(EXPORTS)?;
					begin = self.token();
					name = self.name()?;
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						TO => {
							self.jj_consume_token(TO)?;
							tmp_name = self.name()?;
							names.add(tmp_name);
							'label_61: while true {
								match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
									COMMA => {
									},
									_ => {
										self.jj_la1[181] = self.jj_gen;
										break 'label_61;
									}
								}
								self.jj_consume_token(COMMA)?;
								tmp_name = self.name()?;
								names.add(tmp_name);
							}
						},
						_ => {
							self.jj_la1[182] = self.jj_gen;
							;
						}
					}
					self.jj_consume_token(SEMICOLON)?;
					directive = ModuleExportsDirective::new(&self.range(begin, &self.token()), name, names);
				},
				OPENS => {
					self.jj_consume_token(OPENS)?;
					begin = self.token();
					name = self.name()?;
					match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
						TO => {
							self.jj_consume_token(TO)?;
							tmp_name = self.name()?;
							names.add(tmp_name);
							'label_62: while true {
								match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
									COMMA => {
									},
									_ => {
										self.jj_la1[183] = self.jj_gen;
										break 'label_62;
									}
								}
								self.jj_consume_token(COMMA)?;
								tmp_name = self.name()?;
								names.add(tmp_name);
							}
						},
						_ => {
							self.jj_la1[184] = self.jj_gen;
							;
						}
					}
					self.jj_consume_token(SEMICOLON)?;
					directive = ModuleOpensDirective::new(&self.range(begin, &self.token()), name, names);
				},
				USES => {
					self.jj_consume_token(USES)?;
					begin = self.token();
					name = self.name()?;
					self.jj_consume_token(SEMICOLON)?;
					directive = ModuleUsesDirective::new(&self.range(begin, &self.token()), name);
				},
				PROVIDES => {
					self.jj_consume_token(PROVIDES)?;
					begin = self.token();
					name = self.name()?;
					self.jj_consume_token(WITH)?;
					tmp_name = self.name()?;
					names.add(tmp_name);
					'label_63: while true {
						match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
							COMMA => {
							},
							_ => {
								self.jj_la1[185] = self.jj_gen;
								break 'label_63;
							}
						}
						self.jj_consume_token(COMMA)?;
						tmp_name = self.name()?;
						names.add(tmp_name);
					}
					self.jj_consume_token(SEMICOLON)?;
					directive = ModuleProvidesDirective::new(&self.range(begin, &self.token()), name, names);
				},
				_ => {
					self.jj_la1[186] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
		}
		{
			if "" != null {
				return directive;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/// https://docs.oracle.com/javase/specs/jls/se15/html/jls-7.html#jls-7.7
	/// <pre>{@code
	/// ModuleDeclaration:
	/// {Annotation} [open] module Identifier {. Identifier} { {ModuleDirective} }
	/// }<pre>
	fn module_declaration(&mut self, modifier: &crate::com::github::javaparser::modifier_holder::ModifierHolder) -> crate::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration {
		let mut directives: NodeList<ModuleDirective> = NodeList<ModuleDirective>::new();
		let mut open: bool = false;
		let mut directive: ModuleDirective;
		let mut name: Name;
		let mut begin: JavaToken = modifier.begin;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			OPEN => {
				self.jj_consume_token(OPEN)?;
				open = true;
				begin = self.or_if_invalid(begin, &self.token());
			},
			_ => {
				self.jj_la1[187] = self.jj_gen;
				;
			}
		}
		self.jj_consume_token(MODULE)?;
		begin = self.or_if_invalid(begin, &self.token());
		name = self.name()?;
		self.jj_consume_token(LBRACE)?;
		'label_64: while true {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				REQUIRES => {
				},
				OPENS => {
				},
				USES => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				_ => {
					self.jj_la1[188] = self.jj_gen;
					break 'label_64;
				}
			}
			directive = self.module_directive()?;
			directives = self.add(directives, directive);
		}
		self.jj_consume_token(RBRACE)?;
		{
			if "" != null {
				return ModuleDeclaration::new(&self.range(begin, &self.token()), modifier.annotations, name, open, directives);
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	/* Rules for matching partial inputs.
	 * These rules are needed to properly terminate them -
	 * if we simply use the usual rules, they will ignore everything in the provider
	 * after they matched their desired input, which will lead to unexpected behaviour
	 */
	fn block_parse_start(&mut self) -> crate::com::github::javaparser::ast::stmt::block_stmt::BlockStmt {
		let mut ret: BlockStmt;
		ret = self.block()?;
		self.jj_consume_token(0)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn block_statement_parse_start(&mut self) -> crate::com::github::javaparser::ast::stmt::statement::Statement {
		let mut ret: Statement;
		if self.jj_2_80(3) {
			ret = self.block_statement()?;
		} else {
			match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
				ASSERT => {
				},
				BOOLEAN => {
				},
				BYTE => {
				},
				CHAR => {
				},
				DOUBLE => {
				},
				ENUM => {
				},
				FALSE => {
				},
				FLOAT => {
				},
				INT => {
				},
				LONG => {
				},
				NEW => {
				},
				NULL => {
				},
				PERMITS => {
				},
				RECORD => {
				},
				SEALED => {
				},
				SHORT => {
				},
				STRICTFP => {
				},
				SUPER => {
				},
				THIS => {
				},
				TRUE => {
				},
				VOID => {
				},
				YIELD => {
				},
				REQUIRES => {
				},
				TO => {
				},
				WITH => {
				},
				OPEN => {
				},
				OPENS => {
				},
				USES => {
				},
				MODULE => {
				},
				EXPORTS => {
				},
				PROVIDES => {
				},
				TRANSITIVE => {
				},
				WHEN => {
				},
				LONG_LITERAL => {
				},
				INTEGER_LITERAL => {
				},
				FLOATING_POINT_LITERAL => {
				},
				CHARACTER_LITERAL => {
				},
				STRING_LITERAL => {
				},
				TEXT_BLOCK_LITERAL => {
				},
				IDENTIFIER => {
				},
				LPAREN => {
				},
				AT => {
				},
				LT => {
				},
				UNNAMED_PLACEHOLDER => {
					ret = self.explicit_constructor_invocation()?;
				},
				_ => {
					self.jj_la1[189] = self.jj_gen;
					self.jj_consume_token(-1)?;
					return Err(ParseException::new());
				}
			}
		}
		self.jj_consume_token(0)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn import_declaration_parse_start(&mut self) -> crate::com::github::javaparser::ast::import_declaration::ImportDeclaration {
		let mut ret: ImportDeclaration;
		ret = self.import_declaration()?;
		self.jj_consume_token(0)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn expression_parse_start(&mut self) -> crate::com::github::javaparser::ast::expr::expression::Expression {
		let mut ret: Expression;
		ret = self.expression()?;
		self.jj_consume_token(0)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn annotation_parse_start(&mut self) -> crate::com::github::javaparser::ast::expr::annotation_expr::AnnotationExpr {
		let mut ret: AnnotationExpr;
		ret = self.annotation()?;
		self.jj_consume_token(0)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn annotation_body_declaration_parse_start(&mut self) -> crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration {
		let mut ret: BodyDeclaration<?>;
		ret = self.annotation_body_declaration()?;
		self.jj_consume_token(0)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn class_or_interface_body_declaration_parse_start(&mut self) -> crate::com::github::javaparser::ast::body::body_declaration::BodyDeclaration {
		let mut ret: BodyDeclaration<?>;
		ret = self.class_or_interface_body_declaration()?;
		self.jj_consume_token(0)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn class_or_interface_type_parse_start(&mut self) -> crate::com::github::javaparser::ast::r#type::class_or_interface_type::ClassOrInterfaceType {
		let mut ret: ClassOrInterfaceType;
		ret = self.annotated_class_or_interface_type()?;
		self.jj_consume_token(0)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn result_type_parse_start(&mut self) -> crate::com::github::javaparser::ast::r#type::r#type::Type {
		let mut annotations: NodeList<AnnotationExpr>;
		let mut ret: Type;
		annotations = self.annotations()?;
		ret = self.result_type(annotations)?;
		self.jj_consume_token(0)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn variable_declaration_expression_parse_start(&mut self) -> crate::com::github::javaparser::ast::expr::variable_declaration_expr::VariableDeclarationExpr {
		let mut ret: VariableDeclarationExpr;
		ret = self.variable_declaration_expression()?;
		self.jj_consume_token(0)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn explicit_constructor_invocation_parse_start(&mut self) -> crate::com::github::javaparser::ast::stmt::explicit_constructor_invocation_stmt::ExplicitConstructorInvocationStmt {
		let mut ret: ExplicitConstructorInvocationStmt;
		ret = self.explicit_constructor_invocation()?;
		self.jj_consume_token(0)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn name_parse_start(&mut self) -> crate::com::github::javaparser::ast::expr::name::Name {
		let mut ret: Name;
		ret = self.name()?;
		self.jj_consume_token(0)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn simple_name_parse_start(&mut self) -> crate::com::github::javaparser::ast::expr::simple_name::SimpleName {
		let mut ret: SimpleName;
		ret = self.simple_name()?;
		self.jj_consume_token(0)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn parameter_parse_start(&mut self) -> crate::com::github::javaparser::ast::body::parameter::Parameter {
		let mut ret: Parameter;
		ret = self.parameter()?;
		self.jj_consume_token(0)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn package_declaration_parse_start(&mut self) -> crate::com::github::javaparser::ast::package_declaration::PackageDeclaration {
		let mut ret: PackageDeclaration;
		ret = self.package_declaration()?;
		self.jj_consume_token(0)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn type_declaration_parse_start(&mut self) -> crate::com::github::javaparser::ast::body::type_declaration::TypeDeclaration {
		let mut ret: TypeDeclaration<?>;
		let mut modifier: ModifierHolder;
		modifier = self.modifiers()?;
		match if self.jj_ntk == -1 { self.jj_ntk_f() } else { self.jj_ntk } {
			CLASS => {
			},
			INTERFACE => {
				ret = self.class_or_interface_declaration(modifier)?;
			},
			ENUM => {
				ret = self.enum_declaration(modifier)?;
			},
			AT => {
				ret = self.annotation_type_declaration(modifier)?;
			},
			_ => {
				self.jj_la1[190] = self.jj_gen;
				self.jj_consume_token(-1)?;
				return Err(ParseException::new());
			}
		}
		self.jj_consume_token(0)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn module_declaration_parse_start(&mut self) -> crate::com::github::javaparser::ast::modules::module_declaration::ModuleDeclaration {
		let mut ret: ModuleDeclaration;
		let mut modifiers: ModifierHolder;
		modifiers = self.modifiers()?;
		ret = self.module_declaration(modifiers)?;
		self.jj_consume_token(0)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn module_directive_parse_start(&mut self) -> crate::com::github::javaparser::ast::modules::module_directive::ModuleDirective {
		let mut ret: ModuleDirective;
		ret = self.module_directive()?;
		self.jj_consume_token(0)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn type_parameter_parse_start(&mut self) -> crate::com::github::javaparser::ast::r#type::type_parameter::TypeParameter {
		let mut ret: TypeParameter;
		let mut annotations: NodeList<AnnotationExpr>;
		annotations = self.annotations()?;
		ret = self.type_parameter(annotations)?;
		self.jj_consume_token(0)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn method_declaration_parse_start(&mut self) -> crate::com::github::javaparser::ast::body::method_declaration::MethodDeclaration {
		let mut ret: MethodDeclaration;
		let mut modifier: ModifierHolder;
		modifier = self.modifiers()?;
		ret = self.method_declaration(modifier)?;
		self.jj_consume_token(0)?;
		{
			if "" != null {
				return ret;
			}
		}
		return Err(IllegalStateException::new("Missing return statement in function"));
	}
	fn jj_2_1(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_1());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_1());
			}
		}
		self.jj_save(0, xla);

	}
	fn jj_2_2(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_2());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_2());
			}
		}
		self.jj_save(1, xla);

	}
	fn jj_2_3(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_3());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_3());
			}
		}
		self.jj_save(2, xla);

	}
	fn jj_2_4(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_4());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_4());
			}
		}
		self.jj_save(3, xla);

	}
	fn jj_2_5(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_5());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_5());
			}
		}
		self.jj_save(4, xla);

	}
	fn jj_2_6(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_6());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_6());
			}
		}
		self.jj_save(5, xla);

	}
	fn jj_2_7(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_7());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_7());
			}
		}
		self.jj_save(6, xla);

	}
	fn jj_2_8(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_8());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_8());
			}
		}
		self.jj_save(7, xla);

	}
	fn jj_2_9(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_9());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_9());
			}
		}
		self.jj_save(8, xla);

	}
	fn jj_2_10(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_10());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_10());
			}
		}
		self.jj_save(9, xla);

	}
	fn jj_2_11(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_11());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_11());
			}
		}
		self.jj_save(10, xla);

	}
	fn jj_2_12(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_12());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_12());
			}
		}
		self.jj_save(11, xla);

	}
	fn jj_2_13(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_13());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_13());
			}
		}
		self.jj_save(12, xla);

	}
	fn jj_2_14(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_14());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_14());
			}
		}
		self.jj_save(13, xla);

	}
	fn jj_2_15(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_15());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_15());
			}
		}
		self.jj_save(14, xla);

	}
	fn jj_2_16(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_16());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_16());
			}
		}
		self.jj_save(15, xla);

	}
	fn jj_2_17(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_17());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_17());
			}
		}
		self.jj_save(16, xla);

	}
	fn jj_2_18(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_18());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_18());
			}
		}
		self.jj_save(17, xla);

	}
	fn jj_2_19(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_19());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_19());
			}
		}
		self.jj_save(18, xla);

	}
	fn jj_2_20(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_20());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_20());
			}
		}
		self.jj_save(19, xla);

	}
	fn jj_2_21(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_21());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_21());
			}
		}
		self.jj_save(20, xla);

	}
	fn jj_2_22(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_22());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_22());
			}
		}
		self.jj_save(21, xla);

	}
	fn jj_2_23(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_23());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_23());
			}
		}
		self.jj_save(22, xla);

	}
	fn jj_2_24(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_24());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_24());
			}
		}
		self.jj_save(23, xla);

	}
	fn jj_2_25(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_25());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_25());
			}
		}
		self.jj_save(24, xla);

	}
	fn jj_2_26(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_26());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_26());
			}
		}
		self.jj_save(25, xla);

	}
	fn jj_2_27(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_27());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_27());
			}
		}
		self.jj_save(26, xla);

	}
	fn jj_2_28(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_28());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_28());
			}
		}
		self.jj_save(27, xla);

	}
	fn jj_2_29(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_29());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_29());
			}
		}
		self.jj_save(28, xla);

	}
	fn jj_2_30(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_30());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_30());
			}
		}
		self.jj_save(29, xla);

	}
	fn jj_2_31(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_31());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_31());
			}
		}
		self.jj_save(30, xla);

	}
	fn jj_2_32(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_32());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_32());
			}
		}
		self.jj_save(31, xla);

	}
	fn jj_2_33(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_33());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_33());
			}
		}
		self.jj_save(32, xla);

	}
	fn jj_2_34(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_34());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_34());
			}
		}
		self.jj_save(33, xla);

	}
	fn jj_2_35(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_35());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_35());
			}
		}
		self.jj_save(34, xla);

	}
	fn jj_2_36(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_36());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_36());
			}
		}
		self.jj_save(35, xla);

	}
	fn jj_2_37(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_37());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_37());
			}
		}
		self.jj_save(36, xla);

	}
	fn jj_2_38(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_38());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_38());
			}
		}
		self.jj_save(37, xla);

	}
	fn jj_2_39(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_39());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_39());
			}
		}
		self.jj_save(38, xla);

	}
	fn jj_2_40(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_40());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_40());
			}
		}
		self.jj_save(39, xla);

	}
	fn jj_2_41(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_41());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_41());
			}
		}
		self.jj_save(40, xla);

	}
	fn jj_2_42(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_42());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_42());
			}
		}
		self.jj_save(41, xla);

	}
	fn jj_2_43(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_43());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_43());
			}
		}
		self.jj_save(42, xla);

	}
	fn jj_2_44(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_44());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_44());
			}
		}
		self.jj_save(43, xla);

	}
	fn jj_2_45(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_45());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_45());
			}
		}
		self.jj_save(44, xla);

	}
	fn jj_2_46(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_46());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_46());
			}
		}
		self.jj_save(45, xla);

	}
	fn jj_2_47(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_47());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_47());
			}
		}
		self.jj_save(46, xla);

	}
	fn jj_2_48(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_48());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_48());
			}
		}
		self.jj_save(47, xla);

	}
	fn jj_2_49(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_49());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_49());
			}
		}
		self.jj_save(48, xla);

	}
	fn jj_2_50(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_50());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_50());
			}
		}
		self.jj_save(49, xla);

	}
	fn jj_2_51(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_51());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_51());
			}
		}
		self.jj_save(50, xla);

	}
	fn jj_2_52(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_52());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_52());
			}
		}
		self.jj_save(51, xla);

	}
	fn jj_2_53(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_53());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_53());
			}
		}
		self.jj_save(52, xla);

	}
	fn jj_2_54(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_54());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_54());
			}
		}
		self.jj_save(53, xla);

	}
	fn jj_2_55(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_55());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_55());
			}
		}
		self.jj_save(54, xla);

	}
	fn jj_2_56(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_56());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_56());
			}
		}
		self.jj_save(55, xla);

	}
	fn jj_2_57(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_57());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_57());
			}
		}
		self.jj_save(56, xla);

	}
	fn jj_2_58(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_58());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_58());
			}
		}
		self.jj_save(57, xla);

	}
	fn jj_2_59(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_59());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_59());
			}
		}
		self.jj_save(58, xla);

	}
	fn jj_2_60(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_60());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_60());
			}
		}
		self.jj_save(59, xla);

	}
	fn jj_2_61(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_61());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_61());
			}
		}
		self.jj_save(60, xla);

	}
	fn jj_2_62(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_62());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_62());
			}
		}
		self.jj_save(61, xla);

	}
	fn jj_2_63(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_63());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_63());
			}
		}
		self.jj_save(62, xla);

	}
	fn jj_2_64(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_64());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_64());
			}
		}
		self.jj_save(63, xla);

	}
	fn jj_2_65(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_65());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_65());
			}
		}
		self.jj_save(64, xla);

	}
	fn jj_2_66(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_66());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_66());
			}
		}
		self.jj_save(65, xla);

	}
	fn jj_2_67(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_67());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_67());
			}
		}
		self.jj_save(66, xla);

	}
	fn jj_2_68(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_68());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_68());
			}
		}
		self.jj_save(67, xla);

	}
	fn jj_2_69(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_69());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_69());
			}
		}
		self.jj_save(68, xla);

	}
	fn jj_2_70(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_70());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_70());
			}
		}
		self.jj_save(69, xla);

	}
	fn jj_2_71(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_71());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_71());
			}
		}
		self.jj_save(70, xla);

	}
	fn jj_2_72(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_72());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_72());
			}
		}
		self.jj_save(71, xla);

	}
	fn jj_2_73(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_73());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_73());
			}
		}
		self.jj_save(72, xla);

	}
	fn jj_2_74(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_74());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_74());
			}
		}
		self.jj_save(73, xla);

	}
	fn jj_2_75(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_75());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_75());
			}
		}
		self.jj_save(74, xla);

	}
	fn jj_2_76(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_76());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_76());
			}
		}
		self.jj_save(75, xla);

	}
	fn jj_2_77(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_77());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_77());
			}
		}
		self.jj_save(76, xla);

	}
	fn jj_2_78(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_78());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_78());
			}
		}
		self.jj_save(77, xla);

	}
	fn jj_2_79(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_79());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_79());
			}
		}
		self.jj_save(78, xla);

	}
	fn jj_2_80(&mut self, xla: i32) -> bool {
		self.jj_la = xla;
		self.jj_scanpos = self.token;
		self.jj_lastpos = self.token;
		let r0 = 'try0: {
			return (!self.jj_3_80());
			break 'try0 Ok(());
		};
		match r0 {
			Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {
				return true;
			},
			Err(_) => {
				return true;
			},
			Ok(_) => {
				return (!self.jj_3_80());
			}
		}
		self.jj_save(79, xla);

	}
	fn jj_3_r_459(&mut self) -> bool {
		if self.jj_3_r_471() {
			return true;
		}
		return false;
	}
	fn jj_3_r_117(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_49() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_192() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_49(&mut self) -> bool {
		if self.jj_3_r_118() {
			return true;
		}
		return false;
	}
	fn jj_3_r_300(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_19() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_356() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_67(&mut self) -> bool {
		if self.jj_3_r_129() {
			return true;
		}
		if self.jj_3_r_88() {
			return true;
		}
		if self.jj_3_r_86() {
			return true;
		}
		return false;
	}
	fn jj_3_r_192(&mut self) -> bool {
		if self.jj_scan_token(DOT)? {
			return true;
		}
		if self.jj_scan_token(SUPER)? {
			return true;
		}
		return false;
	}
	fn jj_3_19(&mut self) -> bool {
		if self.jj_3_r_90() {
			return true;
		}
		return false;
	}
	fn jj_3_r_356(&mut self) -> bool {
		if self.jj_3_r_129() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_383() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_384() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_385() {
					self.jj_scanpos = xsp;
					if self.jj_3_r_386() {
						self.jj_scanpos = xsp;
						if self.jj_3_r_387() {
							self.jj_scanpos = xsp;
							if self.jj_3_r_388() {
								self.jj_scanpos = xsp;
								if self.jj_3_r_389() {
									return true;
								}
							}
						}
					}
				}
			}
		}
		return false;
	}
	fn jj_3_r_86(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_scan_token(75)? {
			self.jj_scanpos = xsp;
			if self.jj_scan_token(69)? {
				self.jj_scanpos = xsp;
				if self.jj_scan_token(70)? {
					self.jj_scanpos = xsp;
					if self.jj_scan_token(71)? {
						self.jj_scanpos = xsp;
						if self.jj_scan_token(72)? {
							self.jj_scanpos = xsp;
							if self.jj_scan_token(73)? {
								self.jj_scanpos = xsp;
								if self.jj_scan_token(74)? {
									self.jj_scanpos = xsp;
									if self.jj_scan_token(76)? {
										self.jj_scanpos = xsp;
										if self.jj_scan_token(77)? {
											self.jj_scanpos = xsp;
											if self.jj_scan_token(78)? {
												self.jj_scanpos = xsp;
												if self.jj_scan_token(26)? {
													self.jj_scanpos = xsp;
													if self.jj_scan_token(55)? {
														self.jj_scanpos = xsp;
														if self.jj_scan_token(68)? {
															self.jj_scanpos = xsp;
															if self.jj_scan_token(50)? {
																self.jj_scanpos = xsp;
																if self.jj_scan_token(46)? {
																	self.jj_scanpos = xsp;
																	if self.jj_scan_token(52)? {
																		self.jj_scanpos = xsp;
																		if self.jj_scan_token(79)? {
																			self.jj_scanpos = xsp;
																			if self.jj_scan_token(152)? {
																				self.jj_scanpos = xsp;
																				if self.jj_scan_token(12)? {
																					self.jj_scanpos = xsp;
																					if self.jj_scan_token(98)? {
																						return true;
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
		return false;
	}
	fn jj_3_r_383(&mut self) -> bool {
		if self.jj_3_r_231() {
			return true;
		}
		return false;
	}
	fn jj_3_r_471(&mut self) -> bool {
		if self.jj_3_r_106() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_518() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_118(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_193() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_194() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_384(&mut self) -> bool {
		if self.jj_3_r_139() {
			return true;
		}
		return false;
	}
	fn jj_3_r_385(&mut self) -> bool {
		if self.jj_3_r_410() {
			return true;
		}
		return false;
	}
	fn jj_3_r_193(&mut self) -> bool {
		if self.jj_scan_token(DOT)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_238() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_239() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_240() {
					return true;
				}
			}
		}
		return false;
	}
	fn jj_3_r_518(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_106() {
			return true;
		}
		return false;
	}
	fn jj_3_r_386(&mut self) -> bool {
		if self.jj_3_r_411() {
			return true;
		}
		return false;
	}
	fn jj_3_r_387(&mut self) -> bool {
		if self.jj_3_r_412() {
			return true;
		}
		return false;
	}
	fn jj_3_14(&mut self) -> bool {
		if self.jj_scan_token(RECORD)? {
			return true;
		}
		if self.jj_3_r_91() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_92() {
			self.jj_scanpos = xsp;
		}
		if self.jj_3_r_93() {
			return true;
		}
		return false;
	}
	fn jj_3_r_238(&mut self) -> bool {
		if self.jj_scan_token(THIS)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_388(&mut self) -> bool {
		if self.jj_3_r_66() {
			return true;
		}
		return false;
	}
	fn jj_3_15(&mut self) -> bool {
		if self.jj_scan_token(ENUM)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_239(&mut self) -> bool {
		if self.jj_3_r_268() {
			return true;
		}
		return false;
	}
	fn jj_3_r_240(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_298() {
			self.jj_scanpos = xsp;
		}
		if self.jj_3_r_91() {
			return true;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_299() {
			self.jj_scanpos = xsp;
		}
		return false;
	}
	fn jj_3_r_389(&mut self) -> bool {
		if self.jj_3_r_413() {
			return true;
		}
		return false;
	}
	fn jj_3_16(&mut self) -> bool {
		if self.jj_scan_token(AT)? {
			return true;
		}
		if self.jj_scan_token(INTERFACE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_298(&mut self) -> bool {
		if self.jj_3_r_104() {
			return true;
		}
		return false;
	}
	fn jj_3_17(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_94() {
			self.jj_scanpos = xsp;
		}
		if self.jj_3_r_86()? {
			return true;
		}
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_299(&mut self) -> bool {
		if self.jj_3_r_244() {
			return true;
		}
		return false;
	}
	fn jj_3_r_94(&mut self) -> bool {
		if self.jj_3_r_144() {
			return true;
		}
		return false;
	}
	fn jj_3_18(&mut self) -> bool {
		if self.jj_3_r_88() {
			return true;
		}
		if self.jj_3_r_86()? {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_95() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		xsp = self.jj_scanpos;
		if self.jj_scan_token(108)? {
			self.jj_scanpos = xsp;
			if self.jj_scan_token(113)? {
				self.jj_scanpos = xsp;
				if self.jj_scan_token(107)? {
					return true;
				}
			}
		}
		return false;
	}
	fn jj_3_r_194(&mut self) -> bool {
		if self.jj_scan_token(LBRACKET)? {
			return true;
		}
		if self.jj_3_r_106() {
			return true;
		}
		if self.jj_scan_token(RBRACKET)? {
			return true;
		}
		return false;
	}
	fn jj_3_50(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_123() {
			self.jj_scanpos = xsp;
		}
		if self.jj_3_r_86()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_123(&mut self) -> bool {
		if self.jj_3_r_104() {
			return true;
		}
		return false;
	}
	fn jj_3_r_516(&mut self) -> bool {
		if self.jj_3_r_471() {
			return true;
		}
		return false;
	}
	fn jj_3_r_106(&mut self) -> bool {
		if self.jj_3_r_178() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_242() {
			self.jj_scanpos = xsp;
		}
		return false;
	}
	fn jj_3_r_92(&mut self) -> bool {
		if self.jj_3_r_144() {
			return true;
		}
		return false;
	}
	fn jj_3_r_242(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_33() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_302() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_303() {
					return true;
				}
			}
		}
		return false;
	}
	fn jj_3_r_66(&mut self) -> bool {
		if self.jj_3_r_88() {
			return true;
		}
		if self.jj_3_r_136() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_141() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		return false;
	}
	fn jj_3_33(&mut self) -> bool {
		if self.jj_3_r_105() {
			return true;
		}
		if self.jj_3_r_106() {
			return true;
		}
		return false;
	}
	fn jj_3_r_141(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_136() {
			return true;
		}
		return false;
	}
	fn jj_3_r_95(&mut self) -> bool {
		if self.jj_3_r_147() {
			return true;
		}
		return false;
	}
	fn jj_3_r_302(&mut self) -> bool {
		if self.jj_scan_token(ARROW)? {
			return true;
		}
		if self.jj_3_r_358() {
			return true;
		}
		return false;
	}
	fn jj_3_r_343(&mut self) -> bool {
		if self.jj_scan_token(BREAK)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_375() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_261(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_319() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_320() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_321() {
					self.jj_scanpos = xsp;
					if self.jj_3_r_322() {
						self.jj_scanpos = xsp;
						if self.jj_3_r_323() {
							self.jj_scanpos = xsp;
							if self.jj_3_r_324() {
								self.jj_scanpos = xsp;
								if self.jj_3_r_325() {
									self.jj_scanpos = xsp;
									if self.jj_3_r_326() {
										return true;
									}
								}
							}
						}
					}
				}
			}
		}
		return false;
	}
	fn jj_3_r_375(&mut self) -> bool {
		if self.jj_3_r_91() {
			return true;
		}
		return false;
	}
	fn jj_3_r_303(&mut self) -> bool {
		if self.jj_scan_token(DOUBLECOLON)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_359() {
			self.jj_scanpos = xsp;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_360() {
			self.jj_scanpos = xsp;
			if self.jj_scan_token(42)? {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_319(&mut self) -> bool {
		if self.jj_scan_token(INTEGER_LITERAL)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_359(&mut self) -> bool {
		if self.jj_3_r_104() {
			return true;
		}
		return false;
	}
	fn jj_3_r_320(&mut self) -> bool {
		if self.jj_scan_token(LONG_LITERAL)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_360(&mut self) -> bool {
		if self.jj_3_r_86()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_321(&mut self) -> bool {
		if self.jj_scan_token(FLOATING_POINT_LITERAL)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_322(&mut self) -> bool {
		if self.jj_scan_token(CHARACTER_LITERAL)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_323(&mut self) -> bool {
		if self.jj_scan_token(STRING_LITERAL)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_324(&mut self) -> bool {
		if self.jj_scan_token(TEXT_BLOCK_LITERAL)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_325(&mut self) -> bool {
		if self.jj_3_r_367() {
			return true;
		}
		return false;
	}
	fn jj_3_r_128(&mut self) -> bool {
		if self.jj_scan_token(YIELD)? {
			return true;
		}
		if self.jj_3_r_106() {
			return true;
		}
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_326(&mut self) -> bool {
		if self.jj_3_r_134() {
			return true;
		}
		return false;
	}
	fn jj_3_r_136(&mut self) -> bool {
		if self.jj_3_r_120() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_207() {
			self.jj_scanpos = xsp;
		}
		return false;
	}
	fn jj_3_r_207(&mut self) -> bool {
		if self.jj_scan_token(ASSIGN)? {
			return true;
		}
		if self.jj_3_r_96() {
			return true;
		}
		return false;
	}
	fn jj_3_r_105(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_166() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_167() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_168() {
					self.jj_scanpos = xsp;
					if self.jj_3_r_169() {
						self.jj_scanpos = xsp;
						if self.jj_3_r_170() {
							self.jj_scanpos = xsp;
							if self.jj_3_r_171() {
								self.jj_scanpos = xsp;
								if self.jj_3_r_172() {
									self.jj_scanpos = xsp;
									if self.jj_3_r_173() {
										self.jj_scanpos = xsp;
										if self.jj_3_r_174() {
											self.jj_scanpos = xsp;
											if self.jj_3_r_175() {
												self.jj_scanpos = xsp;
												if self.jj_3_r_176() {
													self.jj_scanpos = xsp;
													if self.jj_3_r_177() {
														return true;
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
		return false;
	}
	fn jj_3_r_166(&mut self) -> bool {
		if self.jj_scan_token(ASSIGN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_167(&mut self) -> bool {
		if self.jj_scan_token(STARASSIGN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_367(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_400() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_401() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_168(&mut self) -> bool {
		if self.jj_scan_token(SLASHASSIGN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_169(&mut self) -> bool {
		if self.jj_scan_token(REMASSIGN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_170(&mut self) -> bool {
		if self.jj_scan_token(PLUSASSIGN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_171(&mut self) -> bool {
		if self.jj_scan_token(MINUSASSIGN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_344(&mut self) -> bool {
		if self.jj_scan_token(CONTINUE)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_376() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_172(&mut self) -> bool {
		if self.jj_scan_token(LSHIFTASSIGN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_400(&mut self) -> bool {
		if self.jj_scan_token(TRUE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_173(&mut self) -> bool {
		if self.jj_scan_token(RSIGNEDSHIFTASSIGN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_174(&mut self) -> bool {
		if self.jj_scan_token(RUNSIGNEDSHIFTASSIGN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_376(&mut self) -> bool {
		if self.jj_3_r_91() {
			return true;
		}
		return false;
	}
	fn jj_3_r_401(&mut self) -> bool {
		if self.jj_scan_token(FALSE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_175(&mut self) -> bool {
		if self.jj_scan_token(ANDASSIGN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_176(&mut self) -> bool {
		if self.jj_scan_token(XORASSIGN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_177(&mut self) -> bool {
		if self.jj_scan_token(ORASSIGN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_134(&mut self) -> bool {
		if self.jj_scan_token(NULL)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_345(&mut self) -> bool {
		if self.jj_scan_token(RETURN)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_377() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_377(&mut self) -> bool {
		if self.jj_3_r_106() {
			return true;
		}
		return false;
	}
	fn jj_3_r_120(&mut self) -> bool {
		if self.jj_3_r_91() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_196() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_178(&mut self) -> bool {
		if self.jj_3_r_234() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_301() {
			self.jj_scanpos = xsp;
		}
		return false;
	}
	fn jj_3_r_196(&mut self) -> bool {
		if self.jj_3_r_147() {
			return true;
		}
		return false;
	}
	fn jj_3_r_301(&mut self) -> bool {
		if self.jj_scan_token(HOOK)? {
			return true;
		}
		if self.jj_3_r_106() {
			return true;
		}
		if self.jj_scan_token(COLON)? {
			return true;
		}
		if self.jj_3_r_106() {
			return true;
		}
		return false;
	}
	fn jj_3_r_244(&mut self) -> bool {
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_304() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(RPAREN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_346(&mut self) -> bool {
		if self.jj_scan_token(THROW)? {
			return true;
		}
		if self.jj_3_r_106() {
			return true;
		}
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_304(&mut self) -> bool {
		if self.jj_3_r_361() {
			return true;
		}
		return false;
	}
	fn jj_3_r_96(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_151() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_152() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_151(&mut self) -> bool {
		if self.jj_3_r_221() {
			return true;
		}
		return false;
	}
	fn jj_3_r_152(&mut self) -> bool {
		if self.jj_3_r_106() {
			return true;
		}
		return false;
	}
	fn jj_3_r_234(&mut self) -> bool {
		if self.jj_3_r_291() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_357() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_361(&mut self) -> bool {
		if self.jj_3_r_106() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_393() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_347(&mut self) -> bool {
		if self.jj_scan_token(SYNCHRONIZED)? {
			return true;
		}
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		if self.jj_3_r_106() {
			return true;
		}
		if self.jj_scan_token(RPAREN)? {
			return true;
		}
		if self.jj_3_r_149() {
			return true;
		}
		return false;
	}
	fn jj_3_r_357(&mut self) -> bool {
		if self.jj_scan_token(SC_OR)? {
			return true;
		}
		if self.jj_3_r_291() {
			return true;
		}
		return false;
	}
	fn jj_3_r_393(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_106() {
			return true;
		}
		return false;
	}
	fn jj_3_1(&mut self) -> bool {
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_221(&mut self) -> bool {
		if self.jj_scan_token(LBRACE)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_394() {
			self.jj_scanpos = xsp;
		}
		xsp = self.jj_scanpos;
		if self.jj_scan_token(108)? {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(RBRACE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_394(&mut self) -> bool {
		if self.jj_3_r_96() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_20() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_20(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_96() {
			return true;
		}
		return false;
	}
	fn jj_3_2(&mut self) -> bool {
		if self.jj_3_r_65() {
			return true;
		}
		return false;
	}
	fn jj_3_r_291(&mut self) -> bool {
		if self.jj_3_r_350() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_390() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_390(&mut self) -> bool {
		if self.jj_scan_token(SC_AND)? {
			return true;
		}
		if self.jj_3_r_350() {
			return true;
		}
		return false;
	}
	fn jj_3_r_268(&mut self) -> bool {
		if self.jj_scan_token(NEW)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_333() {
			self.jj_scanpos = xsp;
		}
		if self.jj_3_r_103() {
			return true;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_334() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_335() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_348(&mut self) -> bool {
		if self.jj_scan_token(TRY)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_378() {
			self.jj_scanpos = xsp;
		}
		if self.jj_3_r_149() {
			return true;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_505() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_506() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_378(&mut self) -> bool {
		if self.jj_3_r_405() {
			return true;
		}
		return false;
	}
	fn jj_3_r_333(&mut self) -> bool {
		if self.jj_3_r_104() {
			return true;
		}
		return false;
	}
	fn jj_3_r_505(&mut self) -> bool {
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_513() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_514() {
			self.jj_scanpos = xsp;
		}
		return false;
	}
	fn jj_3_r_413(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_436() {
			self.jj_scanpos = xsp;
		}
		if self.jj_3_r_103() {
			return true;
		}
		if self.jj_3_r_121() {
			return true;
		}
		if self.jj_3_r_91() {
			return true;
		}
		if self.jj_3_r_93() {
			return true;
		}
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_455() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_456() {
			self.jj_scanpos = xsp;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_457() {
			self.jj_scanpos = xsp;
			if self.jj_scan_token(107)? {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_334(&mut self) -> bool {
		if self.jj_3_r_116() {
			return true;
		}
		if self.jj_3_r_370() {
			return true;
		}
		return false;
	}
	fn jj_3_r_436(&mut self) -> bool {
		if self.jj_3_r_144() {
			return true;
		}
		return false;
	}
	fn jj_3_r_335(&mut self) -> bool {
		if self.jj_3_r_163() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_371() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_372() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_513(&mut self) -> bool {
		if self.jj_scan_token(CATCH)? {
			return true;
		}
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		if self.jj_3_r_129() {
			return true;
		}
		if self.jj_3_r_216() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_517() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		if self.jj_3_r_120() {
			return true;
		}
		if self.jj_scan_token(RPAREN)? {
			return true;
		}
		if self.jj_3_r_149() {
			return true;
		}
		return false;
	}
	fn jj_3_r_350(&mut self) -> bool {
		if self.jj_3_r_379() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_414() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_455(&mut self) -> bool {
		if self.jj_3_r_147() {
			return true;
		}
		return false;
	}
	fn jj_3_r_456(&mut self) -> bool {
		if self.jj_scan_token(THROWS)? {
			return true;
		}
		if self.jj_3_r_293() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_470() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_371(&mut self) -> bool {
		if self.jj_3_r_370() {
			return true;
		}
		return false;
	}
	fn jj_3_r_414(&mut self) -> bool {
		if self.jj_scan_token(BIT_OR)? {
			return true;
		}
		if self.jj_3_r_379() {
			return true;
		}
		return false;
	}
	fn jj_3_r_470(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_293() {
			return true;
		}
		return false;
	}
	fn jj_3_r_517(&mut self) -> bool {
		if self.jj_scan_token(BIT_OR)? {
			return true;
		}
		if self.jj_3_r_293() {
			return true;
		}
		return false;
	}
	fn jj_3_r_372(&mut self) -> bool {
		if self.jj_3_r_244()? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_51() {
			self.jj_scanpos = xsp;
		}
		return false;
	}
	fn jj_3_r_457(&mut self) -> bool {
		if self.jj_3_r_149() {
			return true;
		}
		return false;
	}
	fn jj_3_3(&mut self) -> bool {
		if self.jj_3_r_66()? {
			return true;
		}
		return false;
	}
	fn jj_3_51(&mut self) -> bool {
		if self.jj_3_r_124() {
			return true;
		}
		return false;
	}
	fn jj_3_r_65(&mut self) -> bool {
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_140() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		if self.jj_scan_token(PACKAGE)? {
			return true;
		}
		if self.jj_3_r_67() {
			return true;
		}
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_140(&mut self) -> bool {
		if self.jj_3_r_142() {
			return true;
		}
		return false;
	}
	fn jj_3_r_506(&mut self) -> bool {
		if self.jj_scan_token(FINALLY)? {
			return true;
		}
		if self.jj_3_r_149() {
			return true;
		}
		return false;
	}
	fn jj_3_r_514(&mut self) -> bool {
		if self.jj_scan_token(FINALLY)? {
			return true;
		}
		if self.jj_3_r_149() {
			return true;
		}
		return false;
	}
	fn jj_3_r_293(&mut self) -> bool {
		if self.jj_3_r_103() {
			return true;
		}
		if self.jj_3_r_216() {
			return true;
		}
		return false;
	}
	fn jj_3_r_379(&mut self) -> bool {
		if self.jj_3_r_406() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_437() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_122(&mut self) -> bool {
		if self.jj_3_r_103() {
			return true;
		}
		if self.jj_3_r_88() {
			return true;
		}
		return false;
	}
	fn jj_3_r_437(&mut self) -> bool {
		if self.jj_scan_token(XOR)? {
			return true;
		}
		if self.jj_3_r_406() {
			return true;
		}
		return false;
	}
	fn jj_3_r_370(&mut self) -> bool {
		let mut xsp: Token;
		if self.jj_3_52() {
			return true;
		}
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_52() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_402() {
			self.jj_scanpos = xsp;
		}
		return false;
	}
	fn jj_3_52(&mut self) -> bool {
		if self.jj_3_r_103() {
			return true;
		}
		if self.jj_scan_token(LBRACKET)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_125() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(RBRACKET)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_402(&mut self) -> bool {
		if self.jj_3_r_221()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_125(&mut self) -> bool {
		if self.jj_3_r_106() {
			return true;
		}
		return false;
	}
	fn jj_3_r_405(&mut self) -> bool {
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		if self.jj_3_r_440() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_68() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(RPAREN)? {
			return true;
		}
		return false;
	}
	fn jj_3_68(&mut self) -> bool {
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		return false;
	}
	fn jj_3_4(&mut self) -> bool {
		if self.jj_scan_token(MODULE)? {
			return true;
		}
		if self.jj_3_r_67() {
			return true;
		}
		return false;
	}
	fn jj_3_r_406(&mut self) -> bool {
		if self.jj_3_r_430() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_447() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_93(&mut self) -> bool {
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_150() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(RPAREN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_447(&mut self) -> bool {
		if self.jj_scan_token(BIT_AND)? {
			return true;
		}
		if self.jj_3_r_430() {
			return true;
		}
		return false;
	}
	fn jj_3_r_150(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_218() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_219() {
				return true;
			}
		}
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_220() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_218(&mut self) -> bool {
		if self.jj_3_r_97() {
			return true;
		}
		return false;
	}
	fn jj_3_r_219(&mut self) -> bool {
		if self.jj_3_r_119() {
			return true;
		}
		return false;
	}
	fn jj_3_r_220(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_119() {
			return true;
		}
		return false;
	}
	fn jj_3_r_440(&mut self) -> bool {
		if self.jj_3_r_135() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_69() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_21(&mut self) -> bool {
		if self.jj_3_r_97() {
			return true;
		}
		return false;
	}
	fn jj_3_69(&mut self) -> bool {
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		if self.jj_3_r_135() {
			return true;
		}
		return false;
	}
	fn jj_3_r_232(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_53() {
			self.jj_scanpos = xsp;
			if self.jj_3_54() {
				self.jj_scanpos = xsp;
				if self.jj_3_55() {
					self.jj_scanpos = xsp;
					if self.jj_3_r_275() {
						self.jj_scanpos = xsp;
						if self.jj_3_r_276() {
							self.jj_scanpos = xsp;
							if self.jj_3_r_277() {
								self.jj_scanpos = xsp;
								if self.jj_3_r_278() {
									self.jj_scanpos = xsp;
									if self.jj_3_r_279() {
										self.jj_scanpos = xsp;
										if self.jj_3_r_280() {
											self.jj_scanpos = xsp;
											if self.jj_3_r_281() {
												self.jj_scanpos = xsp;
												if self.jj_3_r_282() {
													self.jj_scanpos = xsp;
													if self.jj_3_r_283() {
														self.jj_scanpos = xsp;
														if self.jj_3_r_284() {
															self.jj_scanpos = xsp;
															if self.jj_3_r_285() {
																self.jj_scanpos = xsp;
																if self.jj_3_r_286() {
																	self.jj_scanpos = xsp;
																	if self.jj_3_r_287() {
																		self.jj_scanpos = xsp;
																		if self.jj_3_r_288() {
																			return true;
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
		return false;
	}
	fn jj_3_r_430(&mut self) -> bool {
		if self.jj_3_r_441() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_465() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_53(&mut self) -> bool {
		if self.jj_3_r_126() {
			return true;
		}
		return false;
	}
	fn jj_3_54(&mut self) -> bool {
		if self.jj_3_r_127() {
			return true;
		}
		return false;
	}
	fn jj_3_r_129(&mut self) -> bool {
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_5() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_465(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_474() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_475() {
				return true;
			}
		}
		if self.jj_3_r_441() {
			return true;
		}
		return false;
	}
	fn jj_3_55(&mut self) -> bool {
		if self.jj_3_r_128()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_275(&mut self) -> bool {
		if self.jj_3_r_149() {
			return true;
		}
		return false;
	}
	fn jj_3_r_276(&mut self) -> bool {
		if self.jj_3_r_336() {
			return true;
		}
		return false;
	}
	fn jj_3_r_277(&mut self) -> bool {
		if self.jj_3_r_337() {
			return true;
		}
		return false;
	}
	fn jj_3_5(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_68() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_69() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_70() {
					self.jj_scanpos = xsp;
					if self.jj_3_r_71() {
						self.jj_scanpos = xsp;
						if self.jj_3_r_72() {
							self.jj_scanpos = xsp;
							if self.jj_3_r_73() {
								self.jj_scanpos = xsp;
								if self.jj_3_r_74() {
									self.jj_scanpos = xsp;
									if self.jj_3_r_75() {
										self.jj_scanpos = xsp;
										if self.jj_3_r_76() {
											self.jj_scanpos = xsp;
											if self.jj_3_r_77() {
												self.jj_scanpos = xsp;
												if self.jj_3_r_78() {
													self.jj_scanpos = xsp;
													if self.jj_3_r_79() {
														self.jj_scanpos = xsp;
														if self.jj_3_r_80() {
															self.jj_scanpos = xsp;
															if self.jj_3_r_81() {
																self.jj_scanpos = xsp;
																if self.jj_3_r_82() {
																	self.jj_scanpos = xsp;
																	if self.jj_3_r_83() {
																		return true;
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
		return false;
	}
	fn jj_3_r_278(&mut self) -> bool {
		if self.jj_3_r_338() {
			return true;
		}
		return false;
	}
	fn jj_3_r_474(&mut self) -> bool {
		if self.jj_scan_token(EQ)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_279(&mut self) -> bool {
		if self.jj_3_r_339() {
			return true;
		}
		return false;
	}
	fn jj_3_r_280(&mut self) -> bool {
		if self.jj_3_r_340() {
			return true;
		}
		return false;
	}
	fn jj_3_r_475(&mut self) -> bool {
		if self.jj_scan_token(NE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_281(&mut self) -> bool {
		if self.jj_3_r_341() {
			return true;
		}
		return false;
	}
	fn jj_3_r_282(&mut self) -> bool {
		if self.jj_3_r_342() {
			return true;
		}
		return false;
	}
	fn jj_3_r_283(&mut self) -> bool {
		if self.jj_3_r_343()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_68(&mut self) -> bool {
		if self.jj_scan_token(PUBLIC)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_284(&mut self) -> bool {
		if self.jj_3_r_344()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_285(&mut self) -> bool {
		if self.jj_3_r_345()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_331(&mut self) -> bool {
		if self.jj_3_r_119() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_368() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_69(&mut self) -> bool {
		if self.jj_scan_token(STATIC)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_286(&mut self) -> bool {
		if self.jj_3_r_346()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_135(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_205() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_206() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_287(&mut self) -> bool {
		if self.jj_3_r_347()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_70(&mut self) -> bool {
		if self.jj_scan_token(PROTECTED)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_288(&mut self) -> bool {
		if self.jj_3_r_348()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_368(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_119() {
			return true;
		}
		return false;
	}
	fn jj_3_r_71(&mut self) -> bool {
		if self.jj_scan_token(PRIVATE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_109(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_179() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_180() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_72(&mut self) -> bool {
		if self.jj_scan_token(FINAL)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_205(&mut self) -> bool {
		if self.jj_3_r_131() {
			return true;
		}
		return false;
	}
	fn jj_3_r_179(&mut self) -> bool {
		if self.jj_3_r_107() {
			return true;
		}
		return false;
	}
	fn jj_3_r_73(&mut self) -> bool {
		if self.jj_scan_token(ABSTRACT)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_74(&mut self) -> bool {
		if self.jj_scan_token(SYNCHRONIZED)? {
			return true;
		}
		return false;
	}
	fn jj_3_70(&mut self) -> bool {
		if self.jj_3_r_129() {
			return true;
		}
		if self.jj_3_r_88() {
			return true;
		}
		if self.jj_3_r_136() {
			return true;
		}
		return false;
	}
	fn jj_3_r_75(&mut self) -> bool {
		if self.jj_scan_token(NATIVE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_180(&mut self) -> bool {
		if self.jj_3_r_235() {
			return true;
		}
		return false;
	}
	fn jj_3_r_76(&mut self) -> bool {
		if self.jj_scan_token(TRANSIENT)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_206(&mut self) -> bool {
		if self.jj_3_r_251() {
			return true;
		}
		return false;
	}
	fn jj_3_r_77(&mut self) -> bool {
		if self.jj_scan_token(VOLATILE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_127(&mut self) -> bool {
		if self.jj_scan_token(ASSERT)? {
			return true;
		}
		if self.jj_3_r_106() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_200() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		return false;
	}
	fn jj_3_34(&mut self) -> bool {
		if self.jj_3_r_107() {
			return true;
		}
		return false;
	}
	fn jj_3_r_78(&mut self) -> bool {
		if self.jj_scan_token(STRICTFP)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_79(&mut self) -> bool {
		if self.jj_scan_token(TRANSITIVE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_200(&mut self) -> bool {
		if self.jj_scan_token(COLON)? {
			return true;
		}
		if self.jj_3_r_106() {
			return true;
		}
		return false;
	}
	fn jj_3_r_80(&mut self) -> bool {
		if self.jj_scan_token(_DEFAULT)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_112(&mut self) -> bool {
		self.jj_looking_ahead = true;
		self.jj_sem_l_a = self.get_token(1).kind == GT && self.get_token(1).realKind == RUNSIGNEDSHIFT;
		self.jj_looking_ahead = false;
		if !self.jj_sem_l_a || self.jj_3_r_182() {
			return true;
		}
		if self.jj_scan_token(GT)? {
			return true;
		}
		if self.jj_scan_token(GT)? {
			return true;
		}
		if self.jj_scan_token(GT)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_81(&mut self) -> bool {
		if self.jj_scan_token(SEALED)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_82(&mut self) -> bool {
		if self.jj_scan_token(NON_SEALED)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_380(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_407() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_408() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_83(&mut self) -> bool {
		if self.jj_3_r_142() {
			return true;
		}
		return false;
	}
	fn jj_3_r_111(&mut self) -> bool {
		self.jj_looking_ahead = true;
		self.jj_sem_l_a = self.get_token(1).kind == GT && self.get_token(1).realKind == RSIGNEDSHIFT;
		self.jj_looking_ahead = false;
		if !self.jj_sem_l_a || self.jj_3_r_181() {
			return true;
		}
		if self.jj_scan_token(GT)? {
			return true;
		}
		if self.jj_scan_token(GT)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_182(&self) -> bool { false }
	fn jj_3_r_407(&mut self) -> bool {
		if self.jj_3_r_108() {
			return true;
		}
		return false;
	}
	fn jj_3_r_408(&mut self) -> bool {
		if self.jj_3_r_109() {
			return true;
		}
		return false;
	}
	fn jj_3_r_126(&mut self) -> bool {
		if self.jj_3_r_91() {
			return true;
		}
		if self.jj_scan_token(COLON)? {
			return true;
		}
		if self.jj_3_r_232() {
			return true;
		}
		return false;
	}
	fn jj_3_r_181(&self) -> bool { false }
	fn jj_3_r_332(&mut self) -> bool {
		if self.jj_3_r_120() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_369() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_35(&mut self) -> bool {
		if self.jj_3_r_108() {
			return true;
		}
		return false;
	}
	fn jj_3_r_369(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_120() {
			return true;
		}
		return false;
	}
	fn jj_3_r_103(&mut self) -> bool {
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_164() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_107(&mut self) -> bool {
		if self.jj_3_r_129() {
			return true;
		}
		if self.jj_3_r_88() {
			return true;
		}
		if self.jj_3_r_91() {
			return true;
		}
		return false;
	}
	fn jj_3_r_164(&mut self) -> bool {
		if self.jj_3_r_142() {
			return true;
		}
		return false;
	}
	fn jj_3_r_149(&mut self) -> bool {
		if self.jj_scan_token(LBRACE)? {
			return true;
		}
		if self.jj_3_r_217() {
			return true;
		}
		if self.jj_scan_token(RBRACE)? {
			return true;
		}
		return false;
	}
	fn jj_3_71(&mut self) -> bool {
		if self.jj_scan_token(AT)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_119(&mut self) -> bool {
		if self.jj_3_r_129() {
			return true;
		}
		if self.jj_3_r_88() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_195() {
			self.jj_scanpos = xsp;
		}
		if self.jj_3_r_120() {
			return true;
		}
		return false;
	}
	fn jj_3_r_231(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_273() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_274() {
				return true;
			}
		}
		if self.jj_3_r_91() {
			return true;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_311() {
			self.jj_scanpos = xsp;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_312() {
			self.jj_scanpos = xsp;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_313() {
			self.jj_scanpos = xsp;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_314() {
			self.jj_scanpos = xsp;
		}
		if self.jj_3_r_124() {
			return true;
		}
		return false;
	}
	fn jj_3_r_235(&mut self) -> bool {
		if self.jj_3_r_129() {
			return true;
		}
		if self.jj_3_r_216() {
			return true;
		}
		if self.jj_3_r_292() {
			return true;
		}
		return false;
	}
	fn jj_3_r_195(&mut self) -> bool {
		if self.jj_3_r_103() {
			return true;
		}
		if self.jj_scan_token(ELLIPSIS)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_273(&mut self) -> bool {
		if self.jj_scan_token(CLASS)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_274(&mut self) -> bool {
		if self.jj_scan_token(INTERFACE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_311(&mut self) -> bool {
		if self.jj_3_r_144() {
			return true;
		}
		return false;
	}
	fn jj_3_r_312(&mut self) -> bool {
		if self.jj_3_r_363() {
			return true;
		}
		return false;
	}
	fn jj_3_r_313(&mut self) -> bool {
		if self.jj_3_r_253() {
			return true;
		}
		return false;
	}
	fn jj_3_r_314(&mut self) -> bool {
		if self.jj_3_r_364() {
			return true;
		}
		return false;
	}
	fn jj_3_r_108(&mut self) -> bool {
		if self.jj_3_r_129() {
			return true;
		}
		if self.jj_scan_token(UNNAMED_PLACEHOLDER)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_97(&mut self) -> bool {
		if self.jj_3_r_103() {
			return true;
		}
		if self.jj_3_r_88() {
			return true;
		}
		if self.jj_3_r_153() {
			return true;
		}
		return false;
	}
	fn jj_3_r_292(&mut self) -> bool {
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_351() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(RPAREN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_142(&mut self) -> bool {
		if self.jj_scan_token(AT)? {
			return true;
		}
		if self.jj_3_r_67() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_255() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_256() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_257() {
					return true;
				}
			}
		}
		return false;
	}
	fn jj_3_r_100(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_156() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_157() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_158() {
					self.jj_scanpos = xsp;
					if self.jj_3_r_159() {
						self.jj_scanpos = xsp;
						if self.jj_3_r_160() {
							self.jj_scanpos = xsp;
							if self.jj_3_r_161() {
								self.jj_scanpos = xsp;
								if self.jj_3_r_162() {
									return true;
								}
							}
						}
					}
				}
			}
		}
		return false;
	}
	fn jj_3_r_351(&mut self) -> bool {
		if self.jj_3_r_380() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_381() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_153(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_222() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(THIS)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_255(&mut self) -> bool {
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_315() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(RPAREN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_222(&mut self) -> bool {
		if self.jj_3_r_67() {
			return true;
		}
		if self.jj_scan_token(DOT)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_381(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_380() {
			return true;
		}
		return false;
	}
	fn jj_3_r_156(&mut self) -> bool {
		if self.jj_3_r_129() {
			return true;
		}
		if self.jj_3_r_231() {
			return true;
		}
		return false;
	}
	fn jj_3_r_315(&mut self) -> bool {
		if self.jj_3_r_365() {
			return true;
		}
		return false;
	}
	fn jj_3_r_256(&mut self) -> bool {
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		if self.jj_3_r_138() {
			return true;
		}
		if self.jj_scan_token(RPAREN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_157(&mut self) -> bool {
		if self.jj_3_r_129() {
			return true;
		}
		if self.jj_3_r_139() {
			return true;
		}
		return false;
	}
	fn jj_3_72(&mut self) -> bool {
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_137() {
			self.jj_scanpos = xsp;
			if self.jj_scan_token(102)? {
				return true;
			}
		}
		return false;
	}
	fn jj_3_22(&mut self) -> bool {
		if self.jj_3_r_67() {
			return true;
		}
		return false;
	}
	fn jj_3_r_139(&mut self) -> bool {
		if self.jj_scan_token(RECORD)? {
			return true;
		}
		if self.jj_3_r_91() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_211() {
			self.jj_scanpos = xsp;
		}
		if self.jj_3_r_93()? {
			return true;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_212() {
			self.jj_scanpos = xsp;
		}
		if self.jj_3_r_213() {
			return true;
		}
		return false;
	}
	fn jj_3_r_257(&self) -> bool { false }
	fn jj_3_56(&mut self) -> bool {
		if self.jj_3_r_129() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_scan_token(19)? {
			self.jj_scanpos = xsp;
			if self.jj_scan_token(39)? {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_158(&mut self) -> bool {
		if self.jj_3_r_128()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_137(&mut self) -> bool {
		if self.jj_3_r_86()? {
			return true;
		}
		if self.jj_scan_token(ASSIGN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_211(&mut self) -> bool {
		if self.jj_3_r_144() {
			return true;
		}
		return false;
	}
	fn jj_3_73(&mut self) -> bool {
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_212(&mut self) -> bool {
		if self.jj_3_r_253() {
			return true;
		}
		return false;
	}
	fn jj_3_r_159(&mut self) -> bool {
		if self.jj_3_r_127()? {
			return true;
		}
		return false;
	}
	fn jj_3_57(&mut self) -> bool {
		if self.jj_3_r_129() {
			return true;
		}
		if self.jj_scan_token(RECORD)? {
			return true;
		}
		if self.jj_3_r_91() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_130() {
			self.jj_scanpos = xsp;
		}
		if self.jj_3_r_93()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_160(&mut self) -> bool {
		if self.jj_3_r_131() {
			return true;
		}
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_441(&mut self) -> bool {
		if self.jj_3_r_460() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_473() {
			self.jj_scanpos = xsp;
		}
		return false;
	}
	fn jj_3_58(&mut self) -> bool {
		if self.jj_3_r_128()? {
			return true;
		}
		return false;
	}
	fn jj_3_59(&mut self) -> bool {
		if self.jj_3_r_127()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_473(&mut self) -> bool {
		if self.jj_scan_token(INSTANCEOF)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_484() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_485() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_365(&mut self) -> bool {
		if self.jj_3_r_398() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_399() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_60(&mut self) -> bool {
		if self.jj_3_r_131() {
			return true;
		}
		return false;
	}
	fn jj_3_r_161(&mut self) -> bool {
		if self.jj_3_r_132() {
			return true;
		}
		return false;
	}
	fn jj_3_r_162(&mut self) -> bool {
		if self.jj_3_r_232() {
			return true;
		}
		return false;
	}
	fn jj_3_r_484(&mut self) -> bool {
		if self.jj_3_r_109() {
			return true;
		}
		return false;
	}
	fn jj_3_r_399(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_398() {
			return true;
		}
		return false;
	}
	fn jj_3_r_412(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_435() {
			self.jj_scanpos = xsp;
		}
		if self.jj_3_r_91() {
			return true;
		}
		if self.jj_3_r_93()? {
			return true;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_454() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(LBRACE)? {
			return true;
		}
		if self.jj_3_r_217() {
			return true;
		}
		if self.jj_scan_token(RBRACE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_485(&mut self) -> bool {
		if self.jj_3_r_293() {
			return true;
		}
		return false;
	}
	fn jj_3_61(&mut self) -> bool {
		if self.jj_3_r_132() {
			return true;
		}
		return false;
	}
	fn jj_3_r_435(&mut self) -> bool {
		if self.jj_3_r_144() {
			return true;
		}
		return false;
	}
	fn jj_3_r_131(&mut self) -> bool {
		if self.jj_3_r_129() {
			return true;
		}
		if self.jj_3_r_88() {
			return true;
		}
		if self.jj_3_r_136() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_201() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_36(&mut self) -> bool {
		if self.jj_3_r_109() {
			return true;
		}
		return false;
	}
	fn jj_3_r_363(&mut self) -> bool {
		if self.jj_scan_token(EXTENDS)? {
			return true;
		}
		if self.jj_3_r_308() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_476() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_454(&mut self) -> bool {
		if self.jj_scan_token(THROWS)? {
			return true;
		}
		if self.jj_3_r_293() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_469() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_476(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_308() {
			return true;
		}
		return false;
	}
	fn jj_3_r_201(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_136() {
			return true;
		}
		return false;
	}
	fn jj_3_r_469(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_293() {
			return true;
		}
		return false;
	}
	fn jj_3_r_130(&mut self) -> bool {
		if self.jj_3_r_144() {
			return true;
		}
		return false;
	}
	fn jj_3_r_398(&mut self) -> bool {
		if self.jj_3_r_91() {
			return true;
		}
		if self.jj_scan_token(ASSIGN)? {
			return true;
		}
		if self.jj_3_r_138() {
			return true;
		}
		return false;
	}
	fn jj_3_r_336(&mut self) -> bool {
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_460(&mut self) -> bool {
		if self.jj_3_r_472() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_483() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_483(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_488() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_489() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_490() {
					self.jj_scanpos = xsp;
					if self.jj_3_r_491() {
						return true;
					}
				}
			}
		}
		if self.jj_3_r_472() {
			return true;
		}
		return false;
	}
	fn jj_3_r_253(&mut self) -> bool {
		if self.jj_scan_token(IMPLEMENTS)? {
			return true;
		}
		if self.jj_3_r_308() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_309() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_309(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_308() {
			return true;
		}
		return false;
	}
	fn jj_3_r_488(&mut self) -> bool {
		if self.jj_scan_token(LT)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_132(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_202() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_203() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_358(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_391() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_392() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_489(&mut self) -> bool {
		if self.jj_scan_token(GT)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_138(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_208() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_209() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_210() {
					return true;
				}
			}
		}
		return false;
	}
	fn jj_3_r_490(&mut self) -> bool {
		if self.jj_scan_token(LE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_491(&mut self) -> bool {
		if self.jj_scan_token(GE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_202(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_243() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(THIS)? {
			return true;
		}
		if self.jj_3_r_244()? {
			return true;
		}
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_391(&mut self) -> bool {
		if self.jj_3_r_106() {
			return true;
		}
		return false;
	}
	fn jj_3_r_208(&mut self) -> bool {
		if self.jj_3_r_142()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_392(&mut self) -> bool {
		if self.jj_3_r_149()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_243(&mut self) -> bool {
		if self.jj_3_r_104() {
			return true;
		}
		return false;
	}
	fn jj_3_r_209(&mut self) -> bool {
		if self.jj_3_r_252() {
			return true;
		}
		return false;
	}
	fn jj_3_r_203(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_245() {
			self.jj_scanpos = xsp;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_246() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(SUPER)? {
			return true;
		}
		if self.jj_3_r_244()? {
			return true;
		}
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_210(&mut self) -> bool {
		if self.jj_3_r_178() {
			return true;
		}
		return false;
	}
	fn jj_3_24(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_99() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(THIS)? {
			return true;
		}
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		return false;
	}
	fn jj_3_74(&mut self) -> bool {
		if self.jj_scan_token(AT)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_245(&mut self) -> bool {
		if self.jj_3_r_98() {
			return true;
		}
		if self.jj_scan_token(DOT)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_99(&mut self) -> bool {
		if self.jj_3_r_104() {
			return true;
		}
		return false;
	}
	fn jj_3_r_246(&mut self) -> bool {
		if self.jj_3_r_104() {
			return true;
		}
		return false;
	}
	fn jj_3_r_337(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_62() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_373() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_374() {
					return true;
				}
			}
		}
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_472(&mut self) -> bool {
		if self.jj_3_r_482() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_37() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_364(&mut self) -> bool {
		if self.jj_scan_token(PERMITS)? {
			return true;
		}
		if self.jj_3_r_308() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_477() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_23(&mut self) -> bool {
		if self.jj_3_r_98() {
			return true;
		}
		if self.jj_scan_token(DOT)? {
			return true;
		}
		return false;
	}
	fn jj_3_62(&mut self) -> bool {
		if self.jj_3_r_133() {
			return true;
		}
		return false;
	}
	fn jj_3_37(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_110() {
			self.jj_scanpos = xsp;
			if self.jj_3_38() {
				self.jj_scanpos = xsp;
				if self.jj_3_39() {
					return true;
				}
			}
		}
		if self.jj_3_r_482() {
			return true;
		}
		return false;
	}
	fn jj_3_r_252(&mut self) -> bool {
		if self.jj_scan_token(LBRACE)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_424() {
			self.jj_scanpos = xsp;
		}
		xsp = self.jj_scanpos;
		if self.jj_scan_token(108)? {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(RBRACE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_477(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_308() {
			return true;
		}
		return false;
	}
	fn jj_3_r_373(&mut self) -> bool {
		if self.jj_3_r_305() {
			return true;
		}
		return false;
	}
	fn jj_3_r_374(&mut self) -> bool {
		if self.jj_3_r_251() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_404() {
			self.jj_scanpos = xsp;
		}
		return false;
	}
	fn jj_3_r_110(&mut self) -> bool {
		if self.jj_scan_token(LSHIFT)? {
			return true;
		}
		return false;
	}
	fn jj_3_38(&mut self) -> bool {
		if self.jj_3_r_111()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_424(&mut self) -> bool {
		if self.jj_3_r_138() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_75() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_39(&mut self) -> bool {
		if self.jj_3_r_112()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_404(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_427() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_428() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_429() {
					return true;
				}
			}
		}
		return false;
	}
	fn jj_3_r_427(&mut self) -> bool {
		if self.jj_scan_token(INCR)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_428(&mut self) -> bool {
		if self.jj_scan_token(DECR)? {
			return true;
		}
		return false;
	}
	fn jj_3_75(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_138() {
			return true;
		}
		return false;
	}
	fn jj_3_r_429(&mut self) -> bool {
		if self.jj_3_r_105() {
			return true;
		}
		if self.jj_3_r_106() {
			return true;
		}
		return false;
	}
	fn jj_3_r_482(&mut self) -> bool {
		if self.jj_3_r_487() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_498() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_217(&mut self) -> bool {
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_25() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_498(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_501() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_502() {
				return true;
			}
		}
		if self.jj_3_r_487() {
			return true;
		}
		return false;
	}
	fn jj_3_25(&mut self) -> bool {
		if self.jj_3_r_100() {
			return true;
		}
		return false;
	}
	fn jj_3_r_411(&mut self) -> bool {
		if self.jj_scan_token(AT)? {
			return true;
		}
		if self.jj_scan_token(INTERFACE)? {
			return true;
		}
		if self.jj_3_r_91() {
			return true;
		}
		if self.jj_3_r_451() {
			return true;
		}
		return false;
	}
	fn jj_3_r_501(&mut self) -> bool {
		if self.jj_scan_token(PLUS)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_410(&mut self) -> bool {
		if self.jj_scan_token(ENUM)? {
			return true;
		}
		if self.jj_3_r_91() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_448() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(LBRACE)? {
			return true;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_449() {
			self.jj_scanpos = xsp;
		}
		xsp = self.jj_scanpos;
		if self.jj_scan_token(108)? {
			self.jj_scanpos = xsp;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_450() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(RBRACE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_502(&mut self) -> bool {
		if self.jj_scan_token(MINUS)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_448(&mut self) -> bool {
		if self.jj_3_r_253()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_449(&mut self) -> bool {
		if self.jj_3_r_84() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_6() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_6(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_84() {
			return true;
		}
		return false;
	}
	fn jj_3_r_338(&mut self) -> bool {
		if self.jj_scan_token(SWITCH)? {
			return true;
		}
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		if self.jj_3_r_106() {
			return true;
		}
		if self.jj_scan_token(RPAREN)? {
			return true;
		}
		if self.jj_scan_token(LBRACE)? {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_503() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		if self.jj_scan_token(RBRACE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_450(&mut self) -> bool {
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_466() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_90(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_148() {
			self.jj_scanpos = xsp;
		}
		if self.jj_3_r_149()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_487(&mut self) -> bool {
		if self.jj_3_r_204() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_500() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_148(&mut self) -> bool {
		if self.jj_scan_token(STATIC)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_466(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_480() {
			self.jj_scanpos = xsp;
			if self.jj_scan_token(107)? {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_480(&mut self) -> bool {
		if self.jj_3_r_300() {
			return true;
		}
		return false;
	}
	fn jj_3_r_503(&mut self) -> bool {
		if self.jj_3_r_409() {
			return true;
		}
		return false;
	}
	fn jj_3_r_500(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_508() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_509() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_510() {
					return true;
				}
			}
		}
		if self.jj_3_r_204() {
			return true;
		}
		return false;
	}
	fn jj_3_r_451(&mut self) -> bool {
		if self.jj_scan_token(LBRACE)? {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_467() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		if self.jj_scan_token(RBRACE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_508(&mut self) -> bool {
		if self.jj_scan_token(STAR)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_467(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_481() {
			self.jj_scanpos = xsp;
			if self.jj_scan_token(107)? {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_481(&mut self) -> bool {
		if self.jj_3_r_486() {
			return true;
		}
		return false;
	}
	fn jj_3_r_509(&mut self) -> bool {
		if self.jj_scan_token(SLASH)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_510(&mut self) -> bool {
		if self.jj_scan_token(REM)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_88(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_145() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_146() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_145(&mut self) -> bool {
		if self.jj_3_r_216() {
			return true;
		}
		return false;
	}
	fn jj_3_r_84(&mut self) -> bool {
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_143() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		if self.jj_3_r_91() {
			return true;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_478() {
			self.jj_scanpos = xsp;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_479() {
			self.jj_scanpos = xsp;
		}
		return false;
	}
	fn jj_3_r_146(&mut self) -> bool {
		if self.jj_3_r_116() {
			return true;
		}
		return false;
	}
	fn jj_3_r_143(&mut self) -> bool {
		if self.jj_3_r_142()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_478(&mut self) -> bool {
		if self.jj_3_r_244()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_479(&mut self) -> bool {
		if self.jj_3_r_124() {
			return true;
		}
		return false;
	}
	fn jj_3_26(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_101() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_102() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_101(&mut self) -> bool {
		if self.jj_3_r_116() {
			return true;
		}
		if self.jj_3_r_103() {
			return true;
		}
		if self.jj_scan_token(LBRACKET)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_355(&mut self) -> bool {
		if self.jj_scan_token(SWITCH)? {
			return true;
		}
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		if self.jj_3_r_106() {
			return true;
		}
		if self.jj_scan_token(RPAREN)? {
			return true;
		}
		if self.jj_scan_token(LBRACE)? {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_382() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		if self.jj_scan_token(RBRACE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_204(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_247() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_248() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_249() {
					self.jj_scanpos = xsp;
					if self.jj_3_r_250() {
						return true;
					}
				}
			}
		}
		return false;
	}
	fn jj_3_r_247(&mut self) -> bool {
		if self.jj_3_r_133() {
			return true;
		}
		return false;
	}
	fn jj_3_r_248(&mut self) -> bool {
		if self.jj_3_r_305() {
			return true;
		}
		return false;
	}
	fn jj_3_r_382(&mut self) -> bool {
		if self.jj_3_r_409() {
			return true;
		}
		return false;
	}
	fn jj_3_r_249(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_306() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_307() {
				return true;
			}
		}
		if self.jj_3_r_204() {
			return true;
		}
		return false;
	}
	fn jj_3_r_486(&mut self) -> bool {
		if self.jj_3_r_129() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_492() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_493() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_494() {
					self.jj_scanpos = xsp;
					if self.jj_3_r_495() {
						self.jj_scanpos = xsp;
						if self.jj_3_r_496() {
							self.jj_scanpos = xsp;
							if self.jj_3_r_497() {
								return true;
							}
						}
					}
				}
			}
		}
		return false;
	}
	fn jj_3_r_306(&mut self) -> bool {
		if self.jj_scan_token(PLUS)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_307(&mut self) -> bool {
		if self.jj_scan_token(MINUS)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_492(&mut self) -> bool {
		if self.jj_3_r_139()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_250(&mut self) -> bool {
		if self.jj_3_r_237() {
			return true;
		}
		return false;
	}
	fn jj_3_r_493(&mut self) -> bool {
		if self.jj_3_r_499() {
			return true;
		}
		return false;
	}
	fn jj_3_r_494(&mut self) -> bool {
		if self.jj_3_r_231() {
			return true;
		}
		return false;
	}
	fn jj_3_r_216(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_259() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_260() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_495(&mut self) -> bool {
		if self.jj_3_r_410()? {
			return true;
		}
		return false;
	}
	fn jj_3_76(&mut self) -> bool {
		if self.jj_3_r_139()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_496(&mut self) -> bool {
		if self.jj_3_r_411()? {
			return true;
		}
		return false;
	}
	fn jj_3_77(&mut self) -> bool {
		if self.jj_3_r_88() {
			return true;
		}
		if self.jj_3_r_86()? {
			return true;
		}
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_144(&mut self) -> bool {
		if self.jj_scan_token(LT)? {
			return true;
		}
		if self.jj_3_r_103() {
			return true;
		}
		if self.jj_3_r_214() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_215() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		if self.jj_scan_token(GT)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_497(&mut self) -> bool {
		if self.jj_3_r_66()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_259(&mut self) -> bool {
		if self.jj_3_r_116() {
			return true;
		}
		let mut xsp: Token;
		if self.jj_3_r_317() {
			return true;
		}
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_317() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_133(&mut self) -> bool {
		if self.jj_scan_token(INCR)? {
			return true;
		}
		if self.jj_3_r_204() {
			return true;
		}
		return false;
	}
	fn jj_3_78(&mut self) -> bool {
		if self.jj_scan_token(ENUM)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_260(&mut self) -> bool {
		if self.jj_3_r_163() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_318() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_317(&mut self) -> bool {
		if self.jj_3_r_147() {
			return true;
		}
		return false;
	}
	fn jj_3_r_215(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_103() {
			return true;
		}
		if self.jj_3_r_214() {
			return true;
		}
		return false;
	}
	fn jj_3_r_102(&mut self) -> bool {
		if self.jj_3_r_163() {
			return true;
		}
		return false;
	}
	fn jj_3_r_318(&mut self) -> bool {
		if self.jj_3_r_147() {
			return true;
		}
		return false;
	}
	fn jj_3_27(&mut self) -> bool {
		if self.jj_3_r_103() {
			return true;
		}
		if self.jj_scan_token(LBRACKET)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_305(&mut self) -> bool {
		if self.jj_scan_token(DECR)? {
			return true;
		}
		if self.jj_3_r_204() {
			return true;
		}
		return false;
	}
	fn jj_3_r_409(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_431() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_432() {
				return true;
			}
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_433() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_434() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_28(&mut self) -> bool {
		if self.jj_3_r_103() {
			return true;
		}
		if self.jj_scan_token(LBRACKET)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_147(&mut self) -> bool {
		if self.jj_3_r_103() {
			return true;
		}
		if self.jj_scan_token(LBRACKET)? {
			return true;
		}
		if self.jj_scan_token(RBRACKET)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_431(&mut self) -> bool {
		if self.jj_scan_token(CASE)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_64() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_442() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_443() {
					return true;
				}
			}
		}
		return false;
	}
	fn jj_3_r_499(&mut self) -> bool {
		if self.jj_3_r_88() {
			return true;
		}
		if self.jj_3_r_91() {
			return true;
		}
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		if self.jj_scan_token(RPAREN)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_507() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_507(&mut self) -> bool {
		if self.jj_3_r_515() {
			return true;
		}
		return false;
	}
	fn jj_3_r_214(&mut self) -> bool {
		if self.jj_3_r_91() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_258() {
			self.jj_scanpos = xsp;
		}
		return false;
	}
	fn jj_3_r_258(&mut self) -> bool {
		if self.jj_3_r_316() {
			return true;
		}
		return false;
	}
	fn jj_3_r_237(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_294() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_295() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_296() {
					self.jj_scanpos = xsp;
					if self.jj_3_r_297() {
						return true;
					}
				}
			}
		}
		return false;
	}
	fn jj_3_64(&mut self) -> bool {
		if self.jj_3_r_134()? {
			return true;
		}
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_scan_token(_DEFAULT)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_294(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_352() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_353() {
				return true;
			}
		}
		if self.jj_3_r_204() {
			return true;
		}
		return false;
	}
	fn jj_3_r_352(&mut self) -> bool {
		if self.jj_scan_token(TILDE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_442(&mut self) -> bool {
		if self.jj_3_r_109() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_461() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_462() {
			self.jj_scanpos = xsp;
		}
		return false;
	}
	fn jj_3_r_295(&mut self) -> bool {
		if self.jj_3_r_113() {
			return true;
		}
		return false;
	}
	fn jj_3_r_353(&mut self) -> bool {
		if self.jj_scan_token(BANG)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_296(&mut self) -> bool {
		if self.jj_3_r_354() {
			return true;
		}
		return false;
	}
	fn jj_3_r_308(&mut self) -> bool {
		if self.jj_3_r_103() {
			return true;
		}
		if self.jj_3_r_163() {
			return true;
		}
		return false;
	}
	fn jj_3_r_297(&mut self) -> bool {
		if self.jj_3_r_355()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_461(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_109() {
			return true;
		}
		return false;
	}
	fn jj_3_65(&mut self) -> bool {
		if self.jj_3_r_109() {
			return true;
		}
		return false;
	}
	fn jj_3_r_462(&mut self) -> bool {
		if self.jj_scan_token(WHEN)? {
			return true;
		}
		if self.jj_3_r_178() {
			return true;
		}
		return false;
	}
	fn jj_3_r_443(&mut self) -> bool {
		if self.jj_3_r_178() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_463() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_40(&mut self) -> bool {
		if self.jj_3_r_113() {
			return true;
		}
		return false;
	}
	fn jj_3_r_515(&mut self) -> bool {
		if self.jj_scan_token(_DEFAULT)? {
			return true;
		}
		if self.jj_3_r_138() {
			return true;
		}
		return false;
	}
	fn jj_3_r_432(&mut self) -> bool {
		if self.jj_scan_token(_DEFAULT)? {
			return true;
		}
		return false;
	}
	fn jj_3_63(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_109() {
			return true;
		}
		return false;
	}
	fn jj_3_r_433(&mut self) -> bool {
		if self.jj_scan_token(COLON)? {
			return true;
		}
		if self.jj_3_r_217() {
			return true;
		}
		return false;
	}
	fn jj_3_r_463(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_178() {
			return true;
		}
		return false;
	}
	fn jj_3_r_316(&mut self) -> bool {
		if self.jj_scan_token(EXTENDS)? {
			return true;
		}
		if self.jj_3_r_308() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_366() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_163(&mut self) -> bool {
		if self.jj_3_r_91() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_29() {
			self.jj_scanpos = xsp;
		}
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_30() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_434(&mut self) -> bool {
		if self.jj_scan_token(ARROW)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_444() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_445() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_446() {
					return true;
				}
			}
		}
		return false;
	}
	fn jj_3_29(&mut self) -> bool {
		if self.jj_3_r_104() {
			return true;
		}
		return false;
	}
	fn jj_3_r_354(&mut self) -> bool {
		if self.jj_3_r_251() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_41() {
			self.jj_scanpos = xsp;
		}
		return false;
	}
	fn jj_3_r_366(&mut self) -> bool {
		if self.jj_scan_token(BIT_AND)? {
			return true;
		}
		if self.jj_3_r_308() {
			return true;
		}
		return false;
	}
	fn jj_3_r_444(&mut self) -> bool {
		if self.jj_3_r_464() {
			return true;
		}
		return false;
	}
	fn jj_3_41(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_114() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_115() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_30(&mut self) -> bool {
		if self.jj_scan_token(DOT)? {
			return true;
		}
		if self.jj_3_r_103() {
			return true;
		}
		if self.jj_3_r_91() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_31() {
			self.jj_scanpos = xsp;
		}
		return false;
	}
	fn jj_3_31(&mut self) -> bool {
		if self.jj_3_r_104() {
			return true;
		}
		return false;
	}
	fn jj_3_r_445(&mut self) -> bool {
		if self.jj_3_r_149()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_114(&mut self) -> bool {
		if self.jj_scan_token(INCR)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_115(&mut self) -> bool {
		if self.jj_scan_token(DECR)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_446(&mut self) -> bool {
		if self.jj_3_r_346()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_104(&mut self) -> bool {
		if self.jj_scan_token(LT)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_165() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(GT)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_113(&mut self) -> bool {
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		if self.jj_3_r_103() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_42() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_183() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_165(&mut self) -> bool {
		if self.jj_3_r_233() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_272() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_124(&mut self) -> bool {
		if self.jj_scan_token(LBRACE)? {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_199() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		if self.jj_scan_token(RBRACE)? {
			return true;
		}
		return false;
	}
	fn jj_3_79(&mut self) -> bool {
		if self.jj_scan_token(REQUIRES)? {
			return true;
		}
		if self.jj_scan_token(TRANSITIVE)? {
			return true;
		}
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_272(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_233() {
			return true;
		}
		return false;
	}
	fn jj_3_r_464(&mut self) -> bool {
		if self.jj_3_r_106() {
			return true;
		}
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_199(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_241() {
			self.jj_scanpos = xsp;
			if self.jj_scan_token(107)? {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_241(&mut self) -> bool {
		if self.jj_3_r_300() {
			return true;
		}
		return false;
	}
	fn jj_3_42(&mut self) -> bool {
		if self.jj_3_r_116() {
			return true;
		}
		if self.jj_scan_token(RPAREN)? {
			return true;
		}
		if self.jj_3_r_204() {
			return true;
		}
		return false;
	}
	fn jj_3_r_183(&mut self) -> bool {
		if self.jj_3_r_216() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_236() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		if self.jj_scan_token(RPAREN)? {
			return true;
		}
		if self.jj_3_r_237() {
			return true;
		}
		return false;
	}
	fn jj_3_r_233(&mut self) -> bool {
		if self.jj_3_r_103() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_289() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_290() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_236(&mut self) -> bool {
		if self.jj_scan_token(BIT_AND)? {
			return true;
		}
		if self.jj_3_r_293() {
			return true;
		}
		return false;
	}
	fn jj_3_r_213(&mut self) -> bool {
		if self.jj_scan_token(LBRACE)? {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_254() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		if self.jj_scan_token(RBRACE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_289(&mut self) -> bool {
		if self.jj_3_r_88() {
			return true;
		}
		return false;
	}
	fn jj_3_r_290(&mut self) -> bool {
		if self.jj_3_r_349() {
			return true;
		}
		return false;
	}
	fn jj_3_r_254(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_310() {
			self.jj_scanpos = xsp;
			if self.jj_scan_token(107)? {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_310(&mut self) -> bool {
		if self.jj_3_r_362() {
			return true;
		}
		return false;
	}
	fn jj_3_r_339(&mut self) -> bool {
		if self.jj_scan_token(IF)? {
			return true;
		}
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		if self.jj_3_r_106() {
			return true;
		}
		if self.jj_scan_token(RPAREN)? {
			return true;
		}
		if self.jj_3_r_232() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_504() {
			self.jj_scanpos = xsp;
		}
		return false;
	}
	fn jj_3_r_349(&mut self) -> bool {
		if self.jj_scan_token(HOOK)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_403() {
			self.jj_scanpos = xsp;
		}
		return false;
	}
	fn jj_3_r_504(&mut self) -> bool {
		if self.jj_scan_token(ELSE)? {
			return true;
		}
		if self.jj_3_r_232() {
			return true;
		}
		return false;
	}
	fn jj_3_r_403(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_425() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_426() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_425(&mut self) -> bool {
		if self.jj_scan_token(EXTENDS)? {
			return true;
		}
		if self.jj_3_r_103() {
			return true;
		}
		if self.jj_3_r_216() {
			return true;
		}
		return false;
	}
	fn jj_3_r_251(&mut self) -> bool {
		if self.jj_3_r_154() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_43() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_426(&mut self) -> bool {
		if self.jj_scan_token(SUPER)? {
			return true;
		}
		if self.jj_3_r_103() {
			return true;
		}
		if self.jj_3_r_216() {
			return true;
		}
		return false;
	}
	fn jj_3_43(&mut self) -> bool {
		if self.jj_3_r_117() {
			return true;
		}
		return false;
	}
	fn jj_3_r_98(&mut self) -> bool {
		if self.jj_3_r_154() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_155() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_340(&mut self) -> bool {
		if self.jj_scan_token(WHILE)? {
			return true;
		}
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		if self.jj_3_r_106() {
			return true;
		}
		if self.jj_scan_token(RPAREN)? {
			return true;
		}
		if self.jj_3_r_232() {
			return true;
		}
		return false;
	}
	fn jj_3_r_362(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_13() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_395() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_155(&mut self) -> bool {
		if self.jj_3_r_118() {
			return true;
		}
		return false;
	}
	fn jj_3_13(&mut self) -> bool {
		if self.jj_3_r_90()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_116(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_184() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_185() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_186() {
					self.jj_scanpos = xsp;
					if self.jj_3_r_187() {
						self.jj_scanpos = xsp;
						if self.jj_3_r_188() {
							self.jj_scanpos = xsp;
							if self.jj_3_r_189() {
								self.jj_scanpos = xsp;
								if self.jj_3_r_190() {
									self.jj_scanpos = xsp;
									if self.jj_3_r_191() {
										return true;
									}
								}
							}
						}
					}
				}
			}
		}
		return false;
	}
	fn jj_3_r_395(&mut self) -> bool {
		if self.jj_3_r_129() {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_415() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_416() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_417() {
					self.jj_scanpos = xsp;
					if self.jj_3_r_418() {
						self.jj_scanpos = xsp;
						if self.jj_3_r_419() {
							self.jj_scanpos = xsp;
							if self.jj_3_r_420() {
								self.jj_scanpos = xsp;
								if self.jj_3_r_421() {
									self.jj_scanpos = xsp;
									if self.jj_3_r_422() {
										return true;
									}
								}
							}
						}
					}
				}
			}
		}
		return false;
	}
	fn jj_3_44(&mut self) -> bool {
		if self.jj_3_r_118() {
			return true;
		}
		return false;
	}
	fn jj_3_80(&mut self) -> bool {
		if self.jj_3_r_100() {
			return true;
		}
		return false;
	}
	fn jj_3_r_184(&mut self) -> bool {
		if self.jj_scan_token(BOOLEAN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_415(&mut self) -> bool {
		if self.jj_3_r_231() {
			return true;
		}
		return false;
	}
	fn jj_3_r_185(&mut self) -> bool {
		if self.jj_scan_token(CHAR)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_341(&mut self) -> bool {
		if self.jj_scan_token(DO)? {
			return true;
		}
		if self.jj_3_r_232() {
			return true;
		}
		if self.jj_scan_token(WHILE)? {
			return true;
		}
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		if self.jj_3_r_106() {
			return true;
		}
		if self.jj_scan_token(RPAREN)? {
			return true;
		}
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_416(&mut self) -> bool {
		if self.jj_3_r_410()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_186(&mut self) -> bool {
		if self.jj_scan_token(BYTE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_154(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_223() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_224() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_225() {
					self.jj_scanpos = xsp;
					if self.jj_3_r_226() {
						self.jj_scanpos = xsp;
						if self.jj_3_r_227() {
							self.jj_scanpos = xsp;
							if self.jj_3_r_228() {
								self.jj_scanpos = xsp;
								if self.jj_3_r_229() {
									self.jj_scanpos = xsp;
									if self.jj_3_r_230() {
										return true;
									}
								}
							}
						}
					}
				}
			}
		}
		return false;
	}
	fn jj_3_r_187(&mut self) -> bool {
		if self.jj_scan_token(SHORT)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_417(&mut self) -> bool {
		if self.jj_3_r_139()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_188(&mut self) -> bool {
		if self.jj_scan_token(INT)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_418(&mut self) -> bool {
		if self.jj_3_r_411()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_189(&mut self) -> bool {
		if self.jj_scan_token(LONG)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_223(&mut self) -> bool {
		if self.jj_3_r_261() {
			return true;
		}
		return false;
	}
	fn jj_3_r_190(&mut self) -> bool {
		if self.jj_scan_token(FLOAT)? {
			return true;
		}
		return false;
	}
	fn jj_3_7(&mut self) -> bool {
		if self.jj_scan_token(ENUM)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_224(&mut self) -> bool {
		if self.jj_scan_token(THIS)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_419(&mut self) -> bool {
		if self.jj_3_r_438() {
			return true;
		}
		return false;
	}
	fn jj_3_r_191(&mut self) -> bool {
		if self.jj_scan_token(DOUBLE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_225(&mut self) -> bool {
		if self.jj_scan_token(SUPER)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_262() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_263() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_8(&mut self) -> bool {
		if self.jj_scan_token(RECORD)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_420(&mut self) -> bool {
		if self.jj_3_r_412()? {
			return true;
		}
		return false;
	}
	fn jj_3_9(&mut self) -> bool {
		if self.jj_scan_token(AT)? {
			return true;
		}
		if self.jj_scan_token(INTERFACE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_421(&mut self) -> bool {
		if self.jj_3_r_66()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_262(&mut self) -> bool {
		if self.jj_scan_token(DOT)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_327() {
			self.jj_scanpos = xsp;
		}
		if self.jj_3_r_91() {
			return true;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_328() {
			self.jj_scanpos = xsp;
		}
		return false;
	}
	fn jj_3_r_422(&mut self) -> bool {
		if self.jj_3_r_413()? {
			return true;
		}
		return false;
	}
	fn jj_3_10(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_85() {
			self.jj_scanpos = xsp;
		}
		if self.jj_3_r_86()? {
			return true;
		}
		if self.jj_scan_token(LBRACE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_327(&mut self) -> bool {
		if self.jj_3_r_104()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_85(&mut self) -> bool {
		if self.jj_3_r_144()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_328(&mut self) -> bool {
		if self.jj_3_r_244()? {
			return true;
		}
		return false;
	}
	fn jj_3_11(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_87() {
			self.jj_scanpos = xsp;
		}
		if self.jj_3_r_86()? {
			return true;
		}
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_121(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_197() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_198() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_87(&mut self) -> bool {
		if self.jj_3_r_144()? {
			return true;
		}
		return false;
	}
	fn jj_3_12(&mut self) -> bool {
		if self.jj_3_r_88() {
			return true;
		}
		if self.jj_3_r_86()? {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_89() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		xsp = self.jj_scanpos;
		if self.jj_scan_token(108)? {
			self.jj_scanpos = xsp;
			if self.jj_scan_token(113)? {
				self.jj_scanpos = xsp;
				if self.jj_scan_token(107)? {
					return true;
				}
			}
		}
		return false;
	}
	fn jj_3_r_197(&mut self) -> bool {
		if self.jj_scan_token(VOID)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_263(&mut self) -> bool {
		if self.jj_scan_token(DOUBLECOLON)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_329() {
			self.jj_scanpos = xsp;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_330() {
			self.jj_scanpos = xsp;
			if self.jj_scan_token(42)? {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_342(&mut self) -> bool {
		if self.jj_scan_token(FOR)? {
			return true;
		}
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_396() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_397() {
				return true;
			}
		}
		if self.jj_scan_token(RPAREN)? {
			return true;
		}
		if self.jj_3_r_232() {
			return true;
		}
		return false;
	}
	fn jj_3_r_198(&mut self) -> bool {
		if self.jj_3_r_88() {
			return true;
		}
		return false;
	}
	fn jj_3_r_329(&mut self) -> bool {
		if self.jj_3_r_104()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_330(&mut self) -> bool {
		if self.jj_3_r_86()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_226(&mut self) -> bool {
		if self.jj_scan_token(LPAREN)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_264() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_265() {
				self.jj_scanpos = xsp;
				if self.jj_3_r_266() {
					self.jj_scanpos = xsp;
					if self.jj_3_r_267() {
						return true;
					}
				}
			}
		}
		return false;
	}
	fn jj_3_r_396(&mut self) -> bool {
		if self.jj_3_r_131() {
			return true;
		}
		if self.jj_scan_token(COLON)? {
			return true;
		}
		if self.jj_3_r_106() {
			return true;
		}
		return false;
	}
	fn jj_3_r_438(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_452() {
			self.jj_scanpos = xsp;
		}
		if self.jj_3_r_91() {
			return true;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_453() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(LBRACE)? {
			return true;
		}
		if self.jj_3_r_217() {
			return true;
		}
		if self.jj_scan_token(RBRACE)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_264(&mut self) -> bool {
		if self.jj_scan_token(RPAREN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_452(&mut self) -> bool {
		if self.jj_3_r_144()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_265(&mut self) -> bool {
		if self.jj_3_r_331() {
			return true;
		}
		if self.jj_scan_token(RPAREN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_397(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_423() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_511() {
			self.jj_scanpos = xsp;
		}
		if self.jj_scan_token(SEMICOLON)? {
			return true;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_512() {
			self.jj_scanpos = xsp;
		}
		return false;
	}
	fn jj_3_r_67(&mut self) -> bool {
		if self.jj_3_r_86()? {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_32() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_r_423(&mut self) -> bool {
		if self.jj_3_r_439() {
			return true;
		}
		return false;
	}
	fn jj_3_r_266(&mut self) -> bool {
		if self.jj_3_r_332() {
			return true;
		}
		if self.jj_scan_token(RPAREN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_453(&mut self) -> bool {
		if self.jj_scan_token(THROWS)? {
			return true;
		}
		if self.jj_3_r_293() {
			return true;
		}
		let mut xsp: Token;
		while true {
			xsp = self.jj_scanpos;
			if self.jj_3_r_468() {
				self.jj_scanpos = xsp;
				break;
			}
		}
		return false;
	}
	fn jj_3_66(&mut self) -> bool {
		if self.jj_3_r_131() {
			return true;
		}
		if self.jj_scan_token(COLON)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_511(&mut self) -> bool {
		if self.jj_3_r_106() {
			return true;
		}
		return false;
	}
	fn jj_3_r_89(&mut self) -> bool {
		if self.jj_3_r_147()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_468(&mut self) -> bool {
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		if self.jj_3_r_293() {
			return true;
		}
		return false;
	}
	fn jj_3_r_512(&mut self) -> bool {
		if self.jj_3_r_516() {
			return true;
		}
		return false;
	}
	fn jj_3_32(&mut self) -> bool {
		if self.jj_scan_token(DOT)? {
			return true;
		}
		if self.jj_3_r_86()? {
			return true;
		}
		return false;
	}
	fn jj_3_45(&mut self) -> bool {
		if self.jj_3_r_119() {
			return true;
		}
		return false;
	}
	fn jj_3_r_267(&mut self) -> bool {
		if self.jj_3_r_106() {
			return true;
		}
		if self.jj_scan_token(RPAREN)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_227(&mut self) -> bool {
		if self.jj_3_r_268()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_228(&mut self) -> bool {
		if self.jj_3_r_121() {
			return true;
		}
		if self.jj_scan_token(DOT)? {
			return true;
		}
		if self.jj_scan_token(CLASS)? {
			return true;
		}
		return false;
	}
	fn jj_3_46(&mut self) -> bool {
		if self.jj_3_r_120() {
			return true;
		}
		if self.jj_scan_token(COMMA)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_229(&mut self) -> bool {
		if self.jj_3_r_122() {
			return true;
		}
		if self.jj_scan_token(DOUBLECOLON)? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_269() {
			self.jj_scanpos = xsp;
		}
		xsp = self.jj_scanpos;
		if self.jj_3_r_270() {
			self.jj_scanpos = xsp;
			if self.jj_scan_token(42)? {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_91(&mut self) -> bool {
		if self.jj_3_r_86()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_269(&mut self) -> bool {
		if self.jj_3_r_104()? {
			return true;
		}
		return false;
	}
	fn jj_3_47(&mut self) -> bool {
		if self.jj_3_r_121() {
			return true;
		}
		if self.jj_scan_token(DOT)? {
			return true;
		}
		if self.jj_scan_token(CLASS)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_270(&mut self) -> bool {
		if self.jj_3_r_86()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_230(&mut self) -> bool {
		if self.jj_3_r_91()? {
			return true;
		}
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_271() {
			self.jj_scanpos = xsp;
		}
		return false;
	}
	fn jj_3_48(&mut self) -> bool {
		if self.jj_3_r_122() {
			return true;
		}
		if self.jj_scan_token(DOUBLECOLON)? {
			return true;
		}
		return false;
	}
	fn jj_3_r_271(&mut self) -> bool {
		if self.jj_3_r_244()? {
			return true;
		}
		return false;
	}
	fn jj_3_r_439(&mut self) -> bool {
		let mut xsp: Token;
		xsp = self.jj_scanpos;
		if self.jj_3_r_458() {
			self.jj_scanpos = xsp;
			if self.jj_3_r_459() {
				return true;
			}
		}
		return false;
	}
	fn jj_3_r_458(&mut self) -> bool {
		if self.jj_3_r_131() {
			return true;
		}
		return false;
	}
	fn jj_consume_token(&mut self, kind: i32) -> crate::com::github::javaparser::token::Token {
		/* final */ let old_token: Token = self.token;
		if self.token.next != null {
			self.token = self.token.next;
		}else {
			self.token.next = self.token_source.get_next_token()?;
			self.token = self.token.next;
		}
		self.jj_ntk = -1;
		if self.token.kind == kind {
			self.jj_gen += 1;
			if { self.jj_gc += 1; self.jj_gc } > 100 {
				self.jj_gc = 0;
				for i in 0..self.jj_2_rtns.length {
					let mut c: JJCalls = self.jj_2_rtns[i];
					while c != null {
						if c.gen < self.jj_gen {
							c.first = null;
						}
						c = c.next;
					}
				}
			}
			return self.token;
		}
		self.token = old_token;
		self.jj_kind = kind;
		return Err(self.generate_parse_exception());
	}
	fn jj_scan_token(&mut self, kind: i32) -> bool {
		if self.jj_scanpos == self.jj_lastpos {
			self.jj_la -= 1;
			if self.jj_scanpos.next == null {
				self.jj_lastpos = self.jj_scanpos = self.jj_scanpos.next = self.token_source.get_next_token()?;
			} else {
				self.jj_lastpos = self.jj_scanpos = self.jj_scanpos.next;
			}
		} else {
			self.jj_scanpos = self.jj_scanpos.next;
		}
		if self.jj_rescan {
			let mut i: i32 = 0;
			let mut tok: Token = self.token;
			while tok != null && tok != self.jj_scanpos {
				i += 1;
				tok = tok.next;
			}
			if tok != null {
				self.jj_add_error_token(kind, i);
			}
		}
		if self.jj_scanpos.kind != kind {
			return true;
		}
		if self.jj_la == 0 && self.jj_scanpos == self.jj_lastpos {
			return Err(self.jj_ls);
		}
		return false;
	}
	fn jj_ntk_f(&mut self) -> i32 {
		/* final */ let nt: Token = self.jj_nt = self.token.next;
		/* final */ let mut ret: i32;
		if nt == null {
			self.token.next = self.token_source.get_next_token()?;
			ret = self.jj_ntk = self.token.next.kind;
		} else {ret = self.jj_ntk = nt.kind;
		}
		return ret;
	}
	fn jj_add_error_token(&mut self, kind: i32, pos: i32) {
		if pos >= 100 {
			return;
		}
		if pos == self.jj_endpos + 1 {
			self.jj_lasttokens[{ let jj_endpos_ = self.jj_endpos; self.jj_endpos += 1; jj_endpos_ }] = kind;
		} else if self.jj_endpos != 0 {
			self.jj_expentry = &[0; self.jj_endpos];
			for i in 0..self.jj_endpos {
				self.jj_expentry[i] = self.jj_lasttokens[i];
			}
			for /* final */ oldentry in self.jj_expentries {
				if oldentry.length == self.jj_expentry.length {
					let mut is_matched: bool = true;
					for i in 0..self.jj_expentry.length {
						if oldentry[i] != self.jj_expentry[i] {
							is_matched = false;
							break;
						}
					}
					if is_matched {
						self.jj_expentries.add(self.jj_expentry);
						break;
					}
				}
			}
			if pos != 0 {
				self.jj_endpos = pos;
				self.jj_lasttokens[self.jj_endpos - 1] = kind;
			}
		}
	}
	/// Generate ParseException.
	/// @return new Exception object. Never <code>null</code>
	fn generate_parse_exception(&mut self) -> crate::com::github::javaparser::parse_exception::ParseException {
		self.jj_expentries.clear();
		let la1tokens: [bool; 153] = [false; 153];
		if self.jj_kind >= 0 {
			la1tokens[self.jj_kind] = true;
			self.jj_kind = -1;
		}
		for i in 0..191 {
			if self.jj_la1[i] == self.jj_gen {
				for j in 0..32 {
					if (crate::com::github::javaparser::generated_java_parser::jj_la1_0[i] & (1 << j)) != 0 {
						la1tokens[j] = true;
					}
					if (crate::com::github::javaparser::generated_java_parser::jj_la1_1[i] & (1 << j)) != 0 {
						la1tokens[32 + j] = true;
					}
					if (crate::com::github::javaparser::generated_java_parser::jj_la1_2[i] & (1 << j)) != 0 {
						la1tokens[64 + j] = true;
					}
					if (crate::com::github::javaparser::generated_java_parser::jj_la1_3[i] & (1 << j)) != 0 {
						la1tokens[96 + j] = true;
					}
					if (crate::com::github::javaparser::generated_java_parser::jj_la1_4[i] & (1 << j)) != 0 {
						la1tokens[128 + j] = true;
					}
				}
			}
		}
		for i in 0..153 {
			if la1tokens[i] {
				self.jj_expentry = &[0; 1];
				self.jj_expentry[0] = i;
				self.jj_expentries.add(self.jj_expentry);
			}
		}
		self.jj_endpos = 0;
		self.jj_rescan_token();
		self.jj_add_error_token(0, 0);
		let exptokseq: [[i32; _]; self.jj_expentries.size()] = [[0; _]; self.jj_expentries.size()];
		for i in 0..self.jj_expentries.size() {
			exptokseq[i] = self.jj_expentries.get(i);
		}
		return ParseException::new(self.token, exptokseq, token_image, if self.token_source == null { null } else { GeneratedJavaParserTokenManager.lexStateNames[self.token_source.curLexState] });
	}
	/// @return Always <code>false</code>.
	fn trace_enabled(&self) -> bool { false }
	/// Enable tracing.
	fn enable_tracing(&self) {}
	/// Disable tracing.
	fn disable_tracing(&self) {}
	fn jj_rescan_token(&mut self) /* thrown(com.github.javaparser.GeneratedJavaParser.LookaheadSuccess) */ {
		self.jj_rescan = true;
		for i in 0..80 {
			let r0 = 'try0: {
				let mut p: JJCalls = self.jj_2_rtns[i];
				loop {
					if p.gen > self.jj_gen {
						self.jj_la = p.arg;
						self.jj_scanpos = p.first;
						self.jj_lastpos = p.first;
						match i {
							0 => {
								match self.jj_3_1() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							1 => {
								self.jj_3_2();
							},
							2 => {
								match self.jj_3_3() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							3 => {
								match self.jj_3_4() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							4 => {
								self.jj_3_5();
							},
							5 => {
								match self.jj_3_6() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							6 => {
								match self.jj_3_7() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							7 => {
								match self.jj_3_8() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							8 => {
								match self.jj_3_9() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							9 => {
								match self.jj_3_10() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							10 => {
								match self.jj_3_11() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							11 => {
								match self.jj_3_12() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							12 => {
								match self.jj_3_13() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							13 => {
								match self.jj_3_14() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							14 => {
								match self.jj_3_15() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							15 => {
								match self.jj_3_16() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							16 => {
								match self.jj_3_17() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							17 => {
								match self.jj_3_18() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							18 => {
								self.jj_3_19();
							},
							19 => {
								match self.jj_3_20() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							20 => {
								self.jj_3_21();
							},
							21 => {
								self.jj_3_22();
							},
							22 => {
								match self.jj_3_23() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							23 => {
								match self.jj_3_24() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							24 => {
								self.jj_3_25();
							},
							25 => {
								self.jj_3_26();
							},
							26 => {
								match self.jj_3_27() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							27 => {
								match self.jj_3_28() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							28 => {
								self.jj_3_29();
							},
							29 => {
								match self.jj_3_30() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							30 => {
								self.jj_3_31();
							},
							31 => {
								match self.jj_3_32() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							32 => {
								self.jj_3_33();
							},
							33 => {
								self.jj_3_34();
							},
							34 => {
								self.jj_3_35();
							},
							35 => {
								self.jj_3_36();
							},
							36 => {
								self.jj_3_37();
							},
							37 => {
								match self.jj_3_38() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							38 => {
								match self.jj_3_39() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							39 => {
								self.jj_3_40();
							},
							40 => {
								self.jj_3_41();
							},
							41 => {
								match self.jj_3_42() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							42 => {
								self.jj_3_43();
							},
							43 => {
								self.jj_3_44();
							},
							44 => {
								self.jj_3_45();
							},
							45 => {
								match self.jj_3_46() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							46 => {
								match self.jj_3_47() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							47 => {
								match self.jj_3_48() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							48 => {
								self.jj_3_49();
							},
							49 => {
								match self.jj_3_50() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							50 => {
								self.jj_3_51();
							},
							51 => {
								match self.jj_3_52() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							52 => {
								self.jj_3_53();
							},
							53 => {
								self.jj_3_54();
							},
							54 => {
								match self.jj_3_55() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							55 => {
								match self.jj_3_56() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							56 => {
								match self.jj_3_57() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							57 => {
								match self.jj_3_58() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							58 => {
								match self.jj_3_59() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							59 => {
								self.jj_3_60();
							},
							60 => {
								self.jj_3_61();
							},
							61 => {
								self.jj_3_62();
							},
							62 => {
								match self.jj_3_63() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							63 => {
								match self.jj_3_64() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							64 => {
								self.jj_3_65();
							},
							65 => {
								match self.jj_3_66() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							66 => {
								self.jj_3_67();
							},
							67 => {
								match self.jj_3_68() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							68 => {
								match self.jj_3_69() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							69 => {
								self.jj_3_70();
							},
							70 => {
								match self.jj_3_71() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							71 => {
								match self.jj_3_72() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							72 => {
								match self.jj_3_73() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							73 => {
								match self.jj_3_74() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							74 => {
								match self.jj_3_75() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							75 => {
								match self.jj_3_76() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							76 => {
								match self.jj_3_77() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							77 => {
								match self.jj_3_78() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							78 => {
								match self.jj_3_79() {
									Err(e) => break 'try0 Err(e),
									Ok(s) => s,
								};
							},
							79 => {
								self.jj_3_80();
							}
						}
					}
					p = p.next;
					if !(p != null) {
						break;
					}
				}
				break 'try0 Ok(());
			};
			match r0 {
				Err(ls) if java::lang::instance_of::<LookaheadSuccess>(ls) => {/*  ignore */ 
				},
				Err(_) => (),
				Ok(_) => (),
			}
		}
		self.jj_rescan = false;
	}
	fn jj_save(&self, index: i32, xla: i32) {
		let mut p: JJCalls = self.jj_2_rtns[index];
		while p.gen > self.jj_gen {
			if p.next == null {
				p.next = JJCalls::new();
				p = p.next;
				break;
			}
			p = p.next;
		}
		p.gen = self.jj_gen + xla - self.jj_la;
		p.first = self.token;
		p.arg = xla;
	}
}

impl GeneratedJavaParser {
	// init {  // Rust has no static initializer
	// 	crate::com::github::javaparser::generated_java_parser::GeneratedJavaParser::jj_la1_init_0();
	// 	crate::com::github::javaparser::generated_java_parser::GeneratedJavaParser::jj_la1_init_1();
	// 	crate::com::github::javaparser::generated_java_parser::GeneratedJavaParser::jj_la1_init_2();
	// 	crate::com::github::javaparser::generated_java_parser::GeneratedJavaParser::jj_la1_init_3();
	// 	crate::com::github::javaparser::generated_java_parser::GeneratedJavaParser::jj_la1_init_4();
	// }

	fn jj_la1_init_0() {
		crate::com::github::javaparser::generated_java_parser::jj_la1_0 = &[0xa54cb800, 0x850cb000, 0xa54cb800, 0x1, 0x8504b000, 0x0, 0x0, 0x4001000, 0x0, 0x20400800, 0x80000, 0x0, 0x8000000, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x4001000, 0x0, 0xa54cb800, 0xa54cb800, 0x0, 0x0, 0x0, 0x0, 0x0, 0x8000000, 0x0, 0xa54cb800, 0xa54cb800, 0xa54cb800, 0xa54cb800, 0x80000, 0x8504b000, 0xa54cb800, 0x0, 0x0, 0x0, 0x80000, 0x8504b000, 0xa54cb800, 0x0, 0x0, 0x0, 0x9504b000, 0x9504b000, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0xa544b800, 0x0, 0xa544b800, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x9504b000, 0x0, 0x8104a000, 0x8504b000, 0x8504b000, 0x0, 0x8504b000, 0x8504b000, 0x8000000, 0x8000000, 0x8104a000, 0x8504b000, 0x4001000, 0x0, 0x4001000, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0xa544b800, 0xa544b800, 0x0, 0xa544b800, 0x8504b000, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x9504b000, 0x0, 0x0, 0x9504b000, 0x0, 0x0, 0x8504b000, 0x0, 0x0, 0x0, 0x4001000, 0x0, 0x0, 0x9504b000, 0x0, 0x4001000, 0x0, 0x10000000, 0x4001000, 0x0, 0x0, 0x0, 0x0, 0x0, 0x10000000, 0x10000000, 0x9504b000, 0x0, 0x0, 0x0, 0x8504b000, 0x9504b000, 0x0, 0x95a4f000, 0x0, 0x95a4f000, 0x0, 0x9504b000, 0x0, 0x0, 0x9504b000, 0x410000, 0x410000, 0x0, 0x0, 0x9504b000, 0x410000, 0x9504b000, 0x0, 0x2000000, 0xb544b800, 0x9504b000, 0x9504b000, 0xb544b800, 0x9504b000, 0x0, 0x4001000, 0x4001000, 0x9504b000, 0x0, 0x20000, 0x0, 0x40000000, 0x9504b000, 0x4001000, 0x0, 0x9504b000, 0x9504b000, 0x0, 0xa54cb800, 0xa54cb800, 0x80000, 0x8504b000, 0x400000, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x9504b000, 0x4080000];
	}

	fn jj_la1_init_1() {
		crate::com::github::javaparser::generated_java_parser::jj_la1_1 = &[0x44f7cbd0, 0xb441c0, 0x44f7cbd0, 0x0, 0xb44140, 0x0, 0x400000, 0x944000, 0x0, 0x44d38a00, 0x80, 0x0, 0x0, 0x8, 0x4000, 0x0, 0x8, 0x0, 0x0, 0x0, 0x8, 0x944000, 0x0, 0x44f7cbc0, 0x44f7cbc0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x44f7cbc0, 0x44f7cbc0, 0x44f7cbc0, 0x44f7cbc0, 0x80, 0xb44140, 0x44f7cbc0, 0x0, 0x0, 0x20000000, 0x80, 0xb44140, 0x44f7cbc0, 0x0, 0x0, 0x0, 0x8bb45540, 0x8bb45540, 0x0, 0x0, 0x0, 0x0, 0x20000000, 0x0, 0x44f7cb40, 0x0, 0x44f7cb40, 0x0, 0x0, 0x0, 0x0, 0x0, 0x20000000, 0x0, 0x0, 0x89b45540, 0x400000, 0x200140, 0xb44140, 0xb44140, 0x0, 0xb44140, 0xb44140, 0x1000000, 0x1000000, 0x200140, 0xb44140, 0x944000, 0x0, 0x944400, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x44f7cb40, 0x44f7cb40, 0x0, 0x44f7cb40, 0xb44140, 0x20, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x8bb45540, 0x0, 0x0, 0x8bb45540, 0x0, 0x0, 0xb44140, 0x0, 0x0, 0x0, 0x944400, 0x0, 0x0, 0x8bb45540, 0x0, 0x944400, 0x0, 0x89001400, 0x944000, 0x0, 0x0, 0x0, 0x8000400, 0x0, 0x80001000, 0x80000000, 0x8bb45540, 0x0, 0x0, 0x0, 0xb44140, 0x8bb45540, 0x0, 0x9fbc5545, 0x0, 0x9fbc5545, 0x0, 0x8bb45540, 0x0, 0x0, 0x89b45540, 0x0, 0x0, 0x0, 0x0, 0x8bb45540, 0x0, 0x9bb45540, 0x0, 0x0, 0xcff7df40, 0x8bb45540, 0x8bb45540, 0xcff7df40, 0x8bb45540, 0x0, 0x944000, 0x944000, 0x8bb45540, 0x0, 0x0, 0x0, 0x0, 0x89b45540, 0x944000, 0x0, 0x8bb45540, 0x8bb45540, 0x0, 0x44f7cbc0, 0x44f7cbc0, 0x80, 0xb44140, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x89b45540, 0x80];
	}

	fn jj_la1_init_2() {
		crate::com::github::javaparser::generated_java_parser::jj_la1_2 = &[0xfff6, 0xfff2, 0xfff6, 0x0, 0xfff2, 0x0, 0x0, 0xfff0, 0x0, 0x4004, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0xfff0, 0x0, 0xfff6, 0xfff6, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0xfff6, 0xfff6, 0xfff6, 0xfff6, 0x0, 0xfff2, 0xfff6, 0x0, 0x0, 0x0, 0x0, 0xfff2, 0xfff6, 0x0, 0x0, 0x0, 0x6043fff2, 0x6043fff2, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0xfff4, 0x0, 0xfff4, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x6043fff2, 0x0, 0x0, 0xfff0, 0xfff0, 0x0, 0xfff0, 0xfff0, 0x0, 0x0, 0x0, 0xfff2, 0xfff0, 0x0, 0xfff0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0xfff4, 0xfff4, 0x0, 0xfff4, 0xfff0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x6043fff2, 0x0, 0x0, 0x6043fff2, 0x0, 0x0, 0xfff0, 0x0, 0x0, 0x0, 0xfff0, 0x0, 0x0, 0x6043fff2, 0x0, 0xfff0, 0x0, 0x60430000, 0xfff0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x60430000, 0x0, 0x6043fff2, 0x0, 0x0, 0x0, 0xfff0, 0x6043fff2, 0x0, 0x6043fffb, 0x0, 0x6043fffb, 0x0, 0x6043fff2, 0x0, 0x0, 0x6043fff2, 0x0, 0x0, 0x8000, 0x0, 0x6043fff2, 0x0, 0x6043fff2, 0x0, 0x0, 0x6043fff6, 0x6043fff2, 0x6043fff2, 0x6043fff6, 0x6043fff2, 0x0, 0xfff0, 0xfff0, 0x6043fff2, 0x0, 0x0, 0x0, 0x0, 0x6043fff2, 0xfff0, 0x0, 0x6043fff2, 0x6043fff2, 0x0, 0xfff4, 0xfff4, 0x0, 0xfff0, 0x0, 0x0, 0x40, 0x0, 0x40, 0x0, 0x3620, 0x100, 0x3620, 0x6043fff2, 0x0];
	}

	fn jj_la1_init_3() {
		crate::com::github::javaparser::generated_java_parser::jj_la1_3 = &[0x48804, 0x48804, 0x48804, 0x0, 0x48004, 0x8000, 0x0, 0x4, 0x2000, 0x8000, 0x0, 0x40000, 0x0, 0x0, 0x0, 0x40000, 0x0, 0x1000, 0x1000, 0x1000, 0x0, 0x8004, 0x1000, 0x48884, 0x48884, 0x800, 0x8000, 0x20, 0x80, 0x1000, 0x0, 0x0, 0x48884, 0x48884, 0x48884, 0x48884, 0x0, 0x48004, 0x48004, 0x40000, 0x1000, 0x0, 0x0, 0x48004, 0x48004, 0x1000, 0x20000, 0x8200, 0xc01880a5, 0xc01880a5, 0x1000, 0x40000, 0x8200, 0x1000, 0x0, 0x880, 0x8004, 0x1000, 0x8004, 0x1000, 0x1000, 0xc000, 0x40000, 0x1000, 0x0, 0x40000, 0x40000, 0x48025, 0x0, 0x0, 0x4, 0x8004, 0x1000, 0x208004, 0x200004, 0x0, 0x0, 0x0, 0x4, 0x4, 0x40000, 0x4, 0x810000, 0x830000, 0x20000, 0x200000, 0x20000000, 0x10000000, 0x0, 0x0, 0x0, 0x9000000, 0x9000000, 0x8004, 0x8004, 0x1000, 0x8004, 0x8004, 0x0, 0x6040000, 0x6040000, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0xc0188025, 0x180000, 0x180000, 0x8025, 0xc0000000, 0x0, 0x4, 0x40000, 0x20, 0x40000, 0x4, 0x12000, 0x40, 0xc0188025, 0x40000, 0x4, 0x20, 0x21, 0x4, 0x2000, 0x40000, 0x20, 0x0, 0x2200, 0x1, 0x0, 0xc0188025, 0x1000, 0x40000, 0x8220, 0x4, 0xc0188025, 0x80, 0xc00088a5, 0x400000, 0xc00088a5, 0x1000, 0xc01880a5, 0xc0020000, 0xc0020000, 0x80008025, 0x0, 0x0, 0x0, 0x1000, 0xc0188025, 0x0, 0xc01880a5, 0xc00000, 0x0, 0xc0188025, 0xc0188025, 0xc0188025, 0xc0188825, 0xc0188025, 0x1000, 0x4, 0x4, 0xc0188025, 0x20, 0x0, 0x0, 0x0, 0x8025, 0x4, 0x1000, 0xc01880a5, 0xc01880a5, 0x1000, 0x8804, 0x8804, 0x0, 0x8004, 0x0, 0x1000, 0x0, 0x1000, 0x0, 0x1000, 0x0, 0x0, 0x0, 0x48025, 0x8000];
	}

	fn jj_la1_init_4() {
		crate::com::github::javaparser::generated_java_parser::jj_la1_4 = &[0x1000000, 0x1000000, 0x1000000, 0x800000, 0x1000000, 0x0, 0x0, 0x1000000, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x1000000, 0x0, 0x1000000, 0x1000000, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x10, 0x1000000, 0x1000000, 0x1000000, 0x1000000, 0x0, 0x1000000, 0x1000000, 0x0, 0x0, 0x0, 0x0, 0x1000000, 0x1000000, 0x0, 0x0, 0x0, 0x1000003, 0x1000003, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x1000000, 0x0, 0x1000000, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x1000000, 0x0, 0x0, 0x1000000, 0x1000000, 0x0, 0x1000000, 0x1000000, 0x0, 0x0, 0x0, 0x1000000, 0x1000000, 0x0, 0x1000000, 0x0, 0xffe00, 0xffe00, 0x0, 0x0, 0x0, 0x20, 0x40, 0x10, 0x0, 0x0, 0x1000000, 0x1000000, 0x0, 0x1000000, 0x1000000, 0x0, 0x400000, 0x400000, 0x100, 0x3, 0x3, 0x8c, 0x8c, 0x3, 0x1000003, 0x0, 0x0, 0x1000000, 0x0, 0x10, 0x1000000, 0x0, 0x0, 0x0, 0x1000000, 0x0, 0x0, 0x1000003, 0x0, 0x1000000, 0x0, 0x0, 0x1000000, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x1000003, 0x0, 0x0, 0x0, 0x1000000, 0x1000003, 0x0, 0x1000000, 0x0, 0x1000000, 0x0, 0x1000003, 0xffe00, 0xffe00, 0x1000000, 0x0, 0x0, 0x0, 0x0, 0x1000003, 0x0, 0x1000003, 0x0, 0x0, 0x1000003, 0x1000003, 0x1000003, 0x1000003, 0x1000003, 0x0, 0x1000000, 0x1000000, 0x1000003, 0x0, 0x0, 0x20, 0x0, 0x1000000, 0x1000000, 0x0, 0x1000003, 0x1000003, 0x0, 0x1000000, 0x1000000, 0x0, 0x1000000, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x1000000, 0x0];
	}

	pub fn new(stream: &crate::com::github::javaparser::provider::Provider) -> crate::com::github::javaparser::generated_java_parser::GeneratedJavaParser {
		let mut self_ = GeneratedJavaParser {
			base: GeneratedJavaParserBase::new(),
			token_source: null,
			jj_input_stream: null,
			token: null,
			jj_nt: null,
			jj_ntk: 0,
			jj_scanpos: null,
			jj_lastpos: null,
			jj_la: 0,
			jj_looking_ahead: false,
			jj_sem_l_a: false,
			jj_gen: 0,
			jj_la1: &[0; 191],
			jj_2_rtns: &[None; 80],
			jj_rescan: false,
			jj_gc: 0,
			jj_ls: null,
			jj_expentries: null,
			jj_expentry: null,
			jj_kind: -1,
			jj_lasttokens: &[0; 100],
			jj_endpos: 0,
		};

		self_.jj_input_stream = SimpleCharStream::new(stream, 1, 1);
		self_.token_source = GeneratedJavaParserTokenManager::new(self_.jj_input_stream);
		self_.token = Token::new();
		self_.jj_ntk = -1;
		self_.jj_gen = 0;
		for i in 0..191 {
			self_.jj_la1[i] = -1;
		}
		for i in 0..self_.jj_2_rtns.length {
			self_.jj_2_rtns[i] = JJCalls::new();
		}
		self_
	}

	pub fn new(s_d_s_l: &java::lang::String) -> crate::com::github::javaparser::generated_java_parser::GeneratedJavaParser {
		let mut self_ = GeneratedJavaParser::new(StringProvider::new(s_d_s_l));
		self_
	}

	pub fn new(tm: &crate::com::github::javaparser::generated_java_parser_token_manager::GeneratedJavaParserTokenManager) -> crate::com::github::javaparser::generated_java_parser::GeneratedJavaParser {
		let mut self_ = GeneratedJavaParser {
			base: GeneratedJavaParserBase::new(),
			token_source: null,
			jj_input_stream: null,
			token: null,
			jj_nt: null,
			jj_ntk: 0,
			jj_scanpos: null,
			jj_lastpos: null,
			jj_la: 0,
			jj_looking_ahead: false,
			jj_sem_l_a: false,
			jj_gen: 0,
			jj_la1: &[0; 191],
			jj_2_rtns: &[None; 80],
			jj_rescan: false,
			jj_gc: 0,
			jj_ls: null,
			jj_expentries: null,
			jj_expentry: null,
			jj_kind: -1,
			jj_lasttokens: &[0; 100],
			jj_endpos: 0,
		};

		self_.token_source = tm;
		self_.token = Token::new();
		self_.jj_ntk = -1;
		self_.jj_gen = 0;
		for i in 0..191 {
			self_.jj_la1[i] = -1;
		}
		for i in 0..self_.jj_2_rtns.length {
			self_.jj_2_rtns[i] = JJCalls::new();
		}
		self_
	}
}

impl crate::com::github::javaparser::generated_java_parser_constants::GeneratedJavaParserConstants for GeneratedJavaParser {}

static jj_la1_0: &[i32];

static jj_la1_1: &[i32];

static jj_la1_2: &[i32];

static jj_la1_3: &[i32];

static jj_la1_4: &[i32];

struct LookaheadSuccess {
	base: java::lang::IllegalStateException,
}

impl java::io::Serializable for LookaheadSuccess {}

struct JJCalls {
	gen: i32,
	first: crate::com::github::javaparser::token::Token,
	arg: i32,
	next: crate::com::github::javaparser::generated_java_parser::JJCalls,
}