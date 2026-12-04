---
title: "XMLNode"
path: /documentation/foundation/xmlnode
url: https://developer.apple.com/documentation/foundation/xmlnode
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# XMLNode

*Class*

The nodes in the abstract, logical tree structure that represents an XML document.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class XMLNode
```

## Overview

Node objects can be of different kinds, corresponding to the following markup constructs in an XML document: element, attribute, text, processing instruction, namespace, and comment. In addition, a document-node object (specifically, an instance of [`XMLDocument`](xmldocument.md)) represents an XML document in its entirety. [`XMLNode`](xmlnode.md) objects can also represent document type declarations as well as declarations in Document Type Definitions (DTDs). Class factory methods of [`XMLNode`](xmlnode.md) enable you to create nodes of each kind. Only document, element, and DTD nodes may have child nodes.

Among the XML family of classes (excluding [`XMLParser`](xmlparser.md)) the [`XMLNode`](xmlnode.md) class is the base class. Inheriting from it are the classes [`XMLElement`](xmlelement.md), [`XMLDocument`](xmldocument.md), [`XMLDTD`](xmldtd.md), and [`XMLDTDNode`](xmldtdnode.md). [`XMLNode`](xmlnode.md) specifies the interface common to all XML node objects and defines common node behavior and attributes, for example hierarchy level, node name and value, tree traversal, and the ability to emit representative XML markup text.

### Subclassing Notes

You can subclass [`XMLNode`](xmlnode.md) if you want nodes of kinds different from the supported ones, You can also create a subclass with more specialized attributes or behavior than [`XMLNode`](xmlnode.md).

#### Methods to Override

To subclass [`XMLNode`](xmlnode.md) you need to override the primary initializer, [`init(kind:options:)`](xmlnode/init(kind_options_)~12436b.md), and the methods listed below. In most cases, you need only invoke the superclass implementation, adding any subclass-specific code before or after the invocation, as necessary.

| [`kind`](xmlnode/kind-swift.property.md) | [`parent`](xmlnode/parent.md) |
|---|---|
| [`name`](xmlnode/name.md) | [`child(at:)`](xmlnode/child(at_)~4fbdfe.md) |
| [`name`](xmlnode/name.md) | [`childCount`](xmlnode/childcount.md) |
| [`objectValue`](xmlnode/objectvalue.md) | [`children`](xmlnode/children.md) |
| [`objectValue`](xmlnode/objectvalue.md) | [`detach()`](xmlnode/detach().md) |
| [`stringValue`](xmlnode/stringvalue.md) | [`localName`](xmlnode/localname.md) |
| [`setStringValue(_:resolvingEntities:)`](xmlnode/setstringvalue(__resolvingentities_)~a5c96d.md) | [`prefix`](xmlnode/prefix.md) |
| [`index`](xmlnode/index.md) | [`uri`](xmlnode/uri.md) |

By default [`XMLNode`](xmlnode.md) implements the `NSObject` [`isEqual(_:)`](../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md) method to perform a deep comparison: two [`XMLNode`](xmlnode.md) objects are not considered equal unless they have the same name, same child nodes, same attributes, and so on. The comparison looks at the node and its children, but does not include the node’s parent. If you want a different standard of comparison, override `isEqual:`.

#### Special Considerations

Because of the architecture and data model of NSXML, when it parses and processes a source of XML it cannot know about your subclass unless you override the [`XMLDocument`](xmldocument.md) class method [`replacementClass(for:)`](xmldocument/replacementclass(for_)~00c157.md) to return your custom class in place of an NSXML class. If your custom class has no direct NSXML counterpart—for example, it is a subclass of [`XMLNode`](xmlnode.md) that represents CDATA sections—then you can walk the tree after it has been created and insert the new node where appropriate.

## Topics

### Creating and Initializing Node Objects

- [`init(kind:)`](xmlnode/init(kind_)~412385.md) — Returns an `NSXMLNode` instance initialized with the constant indicating node kind.
- [`init(kind:options:)`](xmlnode/init(kind_options_)~12436b.md) — Returns an `NSXMLNode` instance initialized with the constant indicating node kind and one or more initialization options.
- [`document()`](xmlnode/document().md) — Returns an empty document node.
- [`document(withRootElement:)`](xmlnode/document(withrootelement_)~b581d4.md) — Returns an [`XMLDocument`](xmldocument.md) object initialized with a given root element.
- [`element(withName:)`](xmlnode/element(withname_)~bca0f3.md) — Returns an [`XMLElement`](xmlelement.md) object with a given tag identifier, or name
- [`element(withName:children:attributes:)`](xmlnode/element(withname_children_attributes_)~d2e94d.md) — Returns an [`XMLElement`](xmlelement.md) object with the given tag (name), attributes, and children.
- [`element(withName:stringValue:)`](xmlnode/element(withname_stringvalue_)~3fe3c9.md) — Returns an [`XMLElement`](xmlelement.md) object with a single text-node child containing the specified text.
- [`element(withName:uri:)`](xmlnode/element(withname_uri_)~813245.md) — Returns an element whose fully qualified name is specified.
- [`attribute(withName:stringValue:)`](xmlnode/attribute(withname_stringvalue_)~8c0aff.md) — Returns an `NSXMLNode` object representing an attribute node with a given name and string.
- [`attribute(withName:uri:stringValue:)`](xmlnode/attribute(withname_uri_stringvalue_)~0b9ed0.md) — Returns an `NSXMLNode` object representing an attribute node with a given qualified name and string.
- [`text(withStringValue:)`](xmlnode/text(withstringvalue_)~78447b.md) — Returns an `NSXMLNode` object representing a text node with specified content.
- [`comment(withStringValue:)`](xmlnode/comment(withstringvalue_)~0ed1c1.md) — Returns an [`XMLNode`](xmlnode.md) object representing a comment node containing given text.
- [`namespace(withName:stringValue:)`](xmlnode/namespace(withname_stringvalue_)~c9a27a.md) — Returns an `NSXMLNode` object representing a namespace with a specified name and URI.
- [`dtdNode(withXMLString:)`](xmlnode/dtdnode(withxmlstring_)~9101cb.md) — Returns a [`XMLDTDNode`](xmldtdnode.md) object representing the DTD declaration for an element, attribute, entity, or notation based on a given string.
- [`predefinedNamespace(forPrefix:)`](xmlnode/predefinednamespace(forprefix_)~7b5c3e.md) — Returns an `NSXMLNode` object representing one of the predefined namespaces with the specified prefix.
- [`processingInstruction(withName:stringValue:)`](xmlnode/processinginstruction(withname_stringvalue_)~74b037.md) — Returns an `NSXMLNode` object representing a processing instruction with a specified name and value.

### Managing XML Node Objects

- [`index`](xmlnode/index.md) — Returns the index of the receiver identifying its position relative to its sibling nodes.
- [`kind`](xmlnode/kind-swift.property.md) — Returns the kind of node the receiver is as a constant of type [`XMLNode.Kind`](xmlnode/kind-swift.enum.md).
- [`level`](xmlnode/level.md) — Returns the nesting level of the receiver within the tree hierarchy.
- [`name`](xmlnode/name.md) — Returns the name of the receiver.
- [`objectValue`](xmlnode/objectvalue.md) — Returns the object value of the receiver.
- [`stringValue`](xmlnode/stringvalue.md) — Returns the content of the receiver as a string value.
- [`setStringValue(_:resolvingEntities:)`](xmlnode/setstringvalue(__resolvingentities_)~a5c96d.md) — Sets the content of the receiver as a string value and, optionally, resolves character references, predefined entities, and user-defined entities as declared in the associated DTD.
- [setURI:](nsxmlnode-seturi.md) — Sets the URI of the receiver.
- [`uri`](xmlnode/uri.md) — Returns the URI associated with the receiver.

### Navigating the Tree of Nodes

- [`rootDocument`](xmlnode/rootdocument.md) — Returns the [`XMLDocument`](xmldocument.md) object containing the root element and representing the XML document as a whole.
- [`parent`](xmlnode/parent.md) — Returns the parent node of the receiver.
- [`child(at:)`](xmlnode/child(at_)~4fbdfe.md) — Returns the child node of the receiver at the specified location.
- [`childCount`](xmlnode/childcount.md) — Returns the number of child nodes the receiver has.
- [`children`](xmlnode/children.md) — Returns an immutable array containing the child nodes of the receiver (as `NSXMLNode` objects).
- [`next`](xmlnode/next.md) — Returns the next `NSXMLNode` object in document order.
- [`nextSibling`](xmlnode/nextsibling.md) — Returns the next `NSXMLNode` object that is a sibling node to the receiver.
- [`previous`](xmlnode/previous.md) — Returns the previous `NSXMLNode` object in document order.
- [`previousSibling`](xmlnode/previoussibling.md) — Returns the previous `NSXMLNode` object that is a sibling node to the receiver.
- [`detach()`](xmlnode/detach().md) — Detaches the receiver from its parent node.

### Emitting Node Content

- [`xmlString`](xmlnode/xmlstring.md) — Returns the string representation of the receiver as it would appear in an XML document.
- [`xmlString(options:)`](xmlnode/xmlstring(options_)~345bc7.md) — Returns the string representation of the receiver as it would appear in an XML document, with one or more output options specified.
- [`canonicalXMLStringPreservingComments(_:)`](xmlnode/canonicalxmlstringpreservingcomments(__)~424e08.md) — Returns a string object encapsulating the receiver’s XML in canonical form.
- [`description`](xmlnode/description.md)

### Executing Queries

- [`nodes(forXPath:)`](xmlnode/nodes(forxpath_)~9378c8.md) — Returns the nodes resulting from executing an XPath query upon the receiver.
- [`objects(forXQuery:)`](xmlnode/objects(forxquery_)~0aa6e0.md) — Returns the objects resulting from executing an XQuery query upon the receiver.
- [`objects(forXQuery:constants:)`](xmlnode/objects(forxquery_constants_)~13c4a9.md) — Returns the objects resulting from executing an XQuery query upon the receiver.
- [`xPath`](xmlnode/xpath.md) — Returns the XPath expression identifying the receiver’s location in the document tree.

### Managing Namespaces

- [`localName`](xmlnode/localname.md) — Returns the local name of the receiver.
- [`localName(forName:)`](xmlnode/localname(forname_)~95c98e.md) — Returns the local name from the specified qualified name.
- [`prefix`](xmlnode/prefix.md) — Returns the prefix of the receiver’s name.
- [`prefix(forName:)`](xmlnode/prefix(forname_)~035812.md) — Returns the prefix from the specified qualified name.

### Constants

- [`XMLNode.Kind`](xmlnode/kind-swift.enum.md) — `NSXMLNode` declares the following constants of type NSXMLNodeKind for specifying a node’s kind in the initializer methods [`init(kind:)`](xmlnode/init(kind_)~412385.md) and [`init(kind:options:)`](xmlnode/init(kind_options_)~12436b.md):
- [`XMLNode.Options`](xmlnode/options.md) — These constants are input and output options for all `NSXMLNode` objects (unless otherwise indicated), including [`XMLDocument`](xmldocument.md) objects. You can specify these options in the `NSXMLNode` methods [`init(kind:options:)`](xm...

### Initializers

- [`init()`](xmlnode/init().md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`XMLDTD`](xmldtd.md) — A representation of a Document Type Definition.
- [`XMLDTDNode`](xmldtdnode.md) — A representation of element, attribute-list, entity, and notation declarations in a Document Type Definition.
- [`XMLDocument`](xmldocument.md) — An XML document as internalized into a logical tree structure.
- [`XMLElement`](xmlelement.md) — The element nodes in an XML tree structure.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Tree-Based Processing

- [`XMLDTD`](xmldtd.md) — A representation of a Document Type Definition.
- [`XMLDTDNode`](xmldtdnode.md) — A representation of element, attribute-list, entity, and notation declarations in a Document Type Definition.
- [`XMLDocument`](xmldocument.md) — An XML document as internalized into a logical tree structure.
- [`XMLElement`](xmlelement.md) — The element nodes in an XML tree structure.
