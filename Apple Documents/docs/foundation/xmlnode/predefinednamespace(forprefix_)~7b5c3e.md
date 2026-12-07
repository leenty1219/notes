---
title: "predefinedNamespace(forPrefix:)"
path: /documentation/foundation/xmlnode/predefinednamespace(forprefix:)
url: https://developer.apple.com/documentation/foundation/xmlnode/predefinednamespace(forprefix:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# predefinedNamespace(forPrefix:)

*Type Method*

Returns an `NSXMLNode` object representing one of the predefined namespaces with the specified prefix.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class func predefinedNamespace(forPrefix name: String) -> XMLNode?
```

## Parameters

- `name`: A string specifying a prefix for a predefined namespace, for example “xml”, “xs”, or “xsi”.

## Return Value

An `NSXMLNode` object of kind [`XMLNode.Kind.namespace`](kind-swift.enum/namespace.md) or `nil` if the object couldn’t be created. If something other than a predefined-namespace prefix is specified, the method returns `nil`.

## See Also

### Related Documentation

- [`prefix(forName:)`](prefix(forname_)~035812.md) — Returns the prefix from the specified qualified name.
- [`localName(forName:)`](localname(forname_)~95c98e.md) — Returns the local name from the specified qualified name.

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
- [`dtdNode(withXMLString:)`](dtdnode(withxmlstring_)~9101cb.md) — Returns a [`XMLDTDNode`](../xmldtdnode.md) object representing the DTD declaration for an element, attribute, entity, or notation based on a given string.
- [`processingInstruction(withName:stringValue:)`](processinginstruction(withname_stringvalue_)~74b037.md) — Returns an `NSXMLNode` object representing a processing instruction with a specified name and value.
