---
title: "XMLElement"
path: /documentation/foundation/xmlelement
url: https://developer.apple.com/documentation/foundation/xmlelement
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# XMLElement

*Class*

The element nodes in an XML tree structure.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class XMLElement
```

## Mentioned in

- [setURI:](nsxmlnode-seturi.md)

## Overview

An [`XMLElement`](xmlelement.md) object may have child nodes, specifically comment nodes, processing-instruction nodes, text nodes, and other [`XMLElement`](xmlelement.md) nodes. It may also have attribute nodes and namespace nodes associated with it (however, namespace and attribute nodes are not considered children). Any attempt to add a [`XMLDocument`](xmldocument.md) node, [`XMLDTD`](xmldtd.md) node, namespace node, or attribute node as a child raises an exception. If you add a child node to an [`XMLElement`](xmlelement.md) object and that child already has a parent, [`XMLElement`](xmlelement.md) raises an exception; the child must be detached or copied first.

### Subclassing Notes

You can subclass `NSXMLElement` if you want element nodes with more specialized attributes or behavior, for example, paragraph and font attributes that specify how the string value of the element should appear.

#### Methods to Override

To subclass `NSXMLElement` you need to override the primary initializer, [`init(name:uri:)`](xmlelement/init(name_uri_)-1r286~bb5a53.md), and the methods listed below. In most cases, you need only invoke the superclass implementation, adding any subclass-specific code before or after the invocation, as necessary.

| [`addAttribute(_:)`](xmlelement/addattribute(__)~860f43.md) | [`removeNamespace(forPrefix:)`](xmlelement/removenamespace(forprefix_)~efa110.md) |
|---|---|
| [`removeAttribute(forName:)`](xmlelement/removeattribute(forname_)~f53c85.md) | [`namespaces`](xmlelement/namespaces.md) |
| [`attributes`](xmlelement/attributes.md) | [`namespaces`](xmlelement/namespaces.md) |
| [`attribute(forLocalName:uri:)`](xmlelement/attribute(forlocalname_uri_)~384d79.md) | [`insertChild(_:at:)`](xmlelement/insertchild(__at_)~cedfe1.md) |
| [`attributes`](xmlelement/attributes.md) | [`removeChild(at:)`](xmlelement/removechild(at_)~cebde7.md) |
| [`addNamespace(_:)`](xmlelement/addnamespace(__)~1c49b5.md) | [`setChildren(_:)`](xmlelement/setchildren(__)~5367ad.md) |

`NSXMLElement` implements  [`isEqual(_:)`](../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md) to perform a deep comparison: two [`XMLDocument`](xmldocument.md) objects are not considered equal unless they have the same name, same child nodes, same attributes, and so on. If you want a different standard of comparison, override `isEqual:`.

#### Special Considerations

Because of the architecture and data model of NSXML, when it parses and processes a source of XML it cannot know about your subclass unless you override the class method [`replacementClass(for:)`](xmldocument/replacementclass(for_)~00c157.md) to return your custom class in place of an NSXML class. If your custom class has no direct NSXML counterpart—for example, it is a subclass of `NSXMLNode` that represents CDATA sections—then you can walk the tree after it has been created and insert the new node where appropriate.

Note that you can safely set the root element of the XML document (using the `NSXMLDocument` [`setRootElement(_:)`](xmldocument/setrootelement(__)~9a1845.md)method) to be an instance of your subclass because this method only checks to see if the added node is of an element kind (`NSXMLElementKind`). These precautions do not apply, of course, if you are creating an XML tree programmatically.

## Topics

### Initializing NSXMLElement Objects

- [`init(name:)`](xmlelement/init(name_)~532708.md) — Returns an `NSXMLElement` object initialized with the specified name.
- [`init(name:stringValue:)`](xmlelement/init(name_stringvalue_)~83b98d.md) — Returns an `NSXMLElement` object initialized with a specified name and a single text-node child containing a specified value.
- [`init(name:uri:)`](xmlelement/init(name_uri_)-1r286~bb5a53.md) — Returns an `NSXMLElement` object initialized with the specified name and URI.
- [`init(xmlString:)`](xmlelement/init(xmlstring_)-7vkg7~8e82f6.md) — Returns an `NSXMLElement` object created from a specified string containing XML markup.
- [`init(kind:options:)`](xmlelement/init(kind_options_)~12436b.md)

### Obtaining Child Elements

- [`elements(forName:)`](xmlelement/elements(forname_)~5dac64.md) — Returns the child element nodes (as `NSXMLElement` objects) of the receiver that have a specified name.
- [`elements(forLocalName:uri:)`](xmlelement/elements(forlocalname_uri_)~eb69fe.md) — Returns the child element nodes (as `NSXMLElement` objects) of the receiver that are matched with the specified local name and URI.

### Manipulating Child Elements

- [`addChild(_:)`](xmlelement/addchild(__)~e151b5.md) — Adds a child node at the end of the receiver’s current list of children.
- [`insertChild(_:at:)`](xmlelement/insertchild(__at_)~cedfe1.md) — Inserts a new child node at a specified location in the receiver’s list of child nodes.
- [`insertChildren(_:at:)`](xmlelement/insertchildren(__at_)~ae41d1.md) — Inserts an array of child nodes at a specified location in the receiver’s list of children.
- [`removeChild(at:)`](xmlelement/removechild(at_)~cebde7.md) — Removes the child node of the receiver identified by a given index.
- [`replaceChild(at:with:)`](xmlelement/replacechild(at_with_)~c2361d.md) — Replaces a child node at a specified location with another child node.
- [`setChildren(_:)`](xmlelement/setchildren(__)~5367ad.md) — Sets all child nodes of the receiver at once, replacing any existing children.
- [`normalizeAdjacentTextNodesPreservingCDATA(_:)`](xmlelement/normalizeadjacenttextnodespreservingcdata(__)~9d9556.md) — Coalesces adjacent text nodes of the receiver that you have explicitly added, optionally including CDATA sections.

### Handling Attributes

- [`addAttribute(_:)`](xmlelement/addattribute(__)~860f43.md) — Adds an attribute node to the receiver.
- [`attribute(forName:)`](xmlelement/attribute(forname_)~cb024c.md) — Returns the attribute node of the receiver with the specified name.
- [`attribute(forLocalName:uri:)`](xmlelement/attribute(forlocalname_uri_)~384d79.md) — Returns the attribute node of the receiver that is identified by a local name and URI.
- [`attributes`](xmlelement/attributes.md) — Sets all attributes of the receiver at once, replacing any existing attribute nodes.
- [`removeAttribute(forName:)`](xmlelement/removeattribute(forname_)~f53c85.md) — Removes an attribute node identified by name.
- [`setAttributesWith(_:)`](xmlelement/setattributeswith(__)~a5f4c3.md) — Sets the attributes of the receiver based on the key-value pairs specified in the passed dictionary.
- [`setAttributesAs(_:)`](xmlelement/setattributesas(__)~2447ca.md) — Sets the attributes of the receiver based on the key-value pairs specified in the passed-in dictionary. *(deprecated)*

### Setting Element URI

- [setURI:](nsxmlnode-seturi.md) — Sets the URI of the receiver.

### Handling Namespaces

- [`addNamespace(_:)`](xmlelement/addnamespace(__)~1c49b5.md) — Adds a namespace node to the receiver.
- [`namespaces`](xmlelement/namespaces.md) — Sets all of the namespace nodes of the receiver at once, replacing any existing namespace nodes.
- [`namespace(forPrefix:)`](xmlelement/namespace(forprefix_)~f79410.md) — Returns the namespace node with a specified prefix.
- [`removeNamespace(forPrefix:)`](xmlelement/removenamespace(forprefix_)~efa110.md) — Removes a namespace node that is identified by a given prefix.
- [`resolveNamespace(forName:)`](xmlelement/resolvenamespace(forname_)~1bd74f.md) — Returns the namespace node with the prefix matching the given qualified name.
- [`resolvePrefix(forNamespaceURI:)`](xmlelement/resolveprefix(fornamespaceuri_)~2ecd6d.md) — Returns the prefix associated with the specified URI.

### Initializers

- [`init(XMLString:)`](xmlelement/init(xmlstring_)-1wgno~93cd40.md)
- [`init(name:URI:)`](xmlelement/init(name_uri_)-67uti~20f49e.md)

## Relationships

### Inherits From

- [`XMLNode`](xmlnode.md) — The nodes in the abstract, logical tree structure that represents an XML document.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Tree-Based Processing

- [`XMLDTD`](xmldtd.md) — A representation of a Document Type Definition.
- [`XMLDTDNode`](xmldtdnode.md) — A representation of element, attribute-list, entity, and notation declarations in a Document Type Definition.
- [`XMLDocument`](xmldocument.md) — An XML document as internalized into a logical tree structure.
- [`XMLNode`](xmlnode.md) — The nodes in the abstract, logical tree structure that represents an XML document.
