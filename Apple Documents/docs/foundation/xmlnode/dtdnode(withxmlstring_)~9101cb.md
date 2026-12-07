---
title: "dtdNode(withXMLString:)"
path: /documentation/foundation/xmlnode/dtdnode(withxmlstring:)
url: https://developer.apple.com/documentation/foundation/xmlnode/dtdnode(withxmlstring:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# dtdNode(withXMLString:)

*Type Method*

Returns a [`XMLDTDNode`](../xmldtdnode.md) object representing the DTD declaration for an element, attribute, entity, or notation based on a given string.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class func dtdNode(withXMLString string: String) -> Any?
```

## Parameters

- `string`: A string that is a DTD declaration. The receiver parses this string to determine the kind of DTD node to create.

## Return Value

An `NSXMLDTDNode` object representing the DTD declaration or `nil` if the object couldn’t be created.

## Discussion

For example, if `string` is the following:

```objc
<!ENTITY name (#PCDATA)>
```

`NSXMLNode` is able to assign the created node object a kind of [`XMLNode.Kind.entityDeclaration`](kind-swift.enum/entitydeclaration.md) by parsing “ENTITY”.

Note that if an attribute-list declaration (`<!ATTLIST...>` )has multiple attributes `NSXMLNode` only creates an `NSXMLDTDNode` object for the last attribute in the declaration.

## See Also

### Creating and Initializing Node Objects

- [`init(kind:)`](init(kind_)~412385.md) — Returns an `NSXMLNode` instance initialized with the constant indicating node kind.
- [`init(kind:options:)`](init(kind_options_)~12436b.md) — Returns an `NSXMLNode` instance initialized with the constant indicating node kind and one or more initialization options.
- [`document()`](document().md) — Returns an empty document node.
- [`document(withRootElement:)`](document(withrootelement_)~b581d4.md) — Returns an [`XMLDocument`](../xmldocument.md) object initialized with a given root element.
- [`element(withName:)`](element(withname_)~bca0f3.md) — Returns an [`XMLElement`](../xmlelement.md) object with a given tag identifier, or name
- [`element(withName:children:attributes:)`](element(withname_children_attributes_)~d2e94d.md) — Returns an [`XMLElement`](../xmlelement.md) object with the given tag (name), attributes, and children.
- [`element(withName:stringValue:)`](element(withname_stringvalue_)~3fe3c9.md) — Returns an [`XMLElement`](../xmlelement.md) object with a single text-node child containing the specified text.
- [`element(withName:uri:)`](element(withname_uri_)~813245.md) — Returns an element whose fully qualified name is specified.
- [`attribute(withName:stringValue:)`](attribute(withname_stringvalue_)~8c0aff.md) — Returns an `NSXMLNode` object representing an attribute node with a given name and string.
- [`attribute(withName:uri:stringValue:)`](attribute(withname_uri_stringvalue_)~0b9ed0.md) — Returns an `NSXMLNode` object representing an attribute node with a given qualified name and string.
- [`text(withStringValue:)`](text(withstringvalue_)~78447b.md) — Returns an `NSXMLNode` object representing a text node with specified content.
- [`comment(withStringValue:)`](comment(withstringvalue_)~0ed1c1.md) — Returns an [`XMLNode`](../xmlnode.md) object representing a comment node containing given text.
- [`namespace(withName:stringValue:)`](namespace(withname_stringvalue_)~c9a27a.md) — Returns an `NSXMLNode` object representing a namespace with a specified name and URI.
- [`predefinedNamespace(forPrefix:)`](predefinednamespace(forprefix_)~7b5c3e.md) — Returns an `NSXMLNode` object representing one of the predefined namespaces with the specified prefix.
- [`processingInstruction(withName:stringValue:)`](processinginstruction(withname_stringvalue_)~74b037.md) — Returns an `NSXMLNode` object representing a processing instruction with a specified name and value.
