---
title: "init(kind:)"
path: /documentation/foundation/xmlnode/init(kind:)
url: https://developer.apple.com/documentation/foundation/xmlnode/init(kind:)
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(kind:)

*Initializer*

Returns an `NSXMLNode` instance initialized with the constant indicating node kind.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
convenience init(kind: XMLNode.Kind)
```

## Parameters

- `kind`: An `enum` constant of type [`XMLNode.Kind`](kind-swift.enum.md) that indicates the type of node. See Constants for a list of valid NSXMLNodeKind constants.

## Return Value

An `NSXMLNode` object initialized with kind or `nil` if the object couldn’t be created. If `kind` is not a valid NSXMLNodeKind constant, the method returns an `NSXMLNode` object of kind `NSXMLInvalidKind`.

## Discussion

This method invokes [`init(kind:options:)`](init(kind_options_)~12436b.md) with the `options` parameter set to `NSXMLNodeOptionsNone`.

Do not use this initializer for creating instances of [`XMLDTDNode`](../xmldtdnode.md) for attribute-list declarations. Instead, use the [`dtdNode(withXMLString:)`](dtdnode(withxmlstring_)~9101cb.md) class method of this class or the [`init(xmlString:)`](../xmldtdnode/init(xmlstring_)-1dyhd~1f786e.md) method of the `NSXMLDTDNode` class.

## See Also

### Related Documentation

- [Tree-Based XML Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/NSXML_Concepts/NSXML.html#//apple_ref/doc/uid/TP40001269)

### Creating and Initializing Node Objects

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
- [`dtdNode(withXMLString:)`](dtdnode(withxmlstring_)~9101cb.md) — Returns a [`XMLDTDNode`](../xmldtdnode.md) object representing the DTD declaration for an element, attribute, entity, or notation based on a given string.
- [`predefinedNamespace(forPrefix:)`](predefinednamespace(forprefix_)~7b5c3e.md) — Returns an `NSXMLNode` object representing one of the predefined namespaces with the specified prefix.
- [`processingInstruction(withName:stringValue:)`](processinginstruction(withname_stringvalue_)~74b037.md) — Returns an `NSXMLNode` object representing a processing instruction with a specified name and value.
