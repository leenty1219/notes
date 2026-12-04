---
title: "namespace(withName:stringValue:)"
path: /documentation/foundation/xmlnode/namespace(withname:stringvalue:)
url: https://developer.apple.com/documentation/foundation/xmlnode/namespace(withname:stringvalue:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# namespace(withName:stringValue:)

*Type Method*

Returns an `NSXMLNode` object representing a namespace with a specified name and URI.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class func namespace(withName name: String, stringValue: String) -> Any
```

## Parameters

- `name`: A string that is the name of the namespace. Specify an empty string for `name` to get the default namespace.
- `stringValue`: A string that identifies the URI associated with the namespace.

## Return Value

An `NSXMLNode` object of kind [`XMLNode.Kind.namespace`](kind-swift.enum/namespace.md) or `nil` if the object couldn’t be created.

## Discussion

The equivalent namespace declaration in XML markup is `xmlns:``name``="``value``"`.

### Special Considerations

Applications linked on macOS 10.6 or later will throw an exception if the `name` parameter is `nil`.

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
- [`dtdNode(withXMLString:)`](dtdnode(withxmlstring_)~9101cb.md) — Returns a [`XMLDTDNode`](../xmldtdnode.md) object representing the DTD declaration for an element, attribute, entity, or notation based on a given string.
- [`predefinedNamespace(forPrefix:)`](predefinednamespace(forprefix_)~7b5c3e.md) — Returns an `NSXMLNode` object representing one of the predefined namespaces with the specified prefix.
- [`processingInstruction(withName:stringValue:)`](processinginstruction(withname_stringvalue_)~74b037.md) — Returns an `NSXMLNode` object representing a processing instruction with a specified name and value.
