---
title: "XMLDTD"
path: /documentation/foundation/xmldtd
url: https://developer.apple.com/documentation/foundation/xmldtd
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# XMLDTD

*Class*

A representation of a Document Type Definition.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class XMLDTD
```

## Overview

An instance of the [`XMLDTD`](xmldtd.md) class is held as a property of an [`XMLDocument`](xmldocument.md) instance, accessed through the [`XMLDocument`](xmldocument.md) property [`dtd`](xmldocument/dtd.md).

In the data model, an [`XMLDTD`](xmldtd.md) object is conceptually similar to namespace and attribute nodes: it is not considered to be a child of the [`XMLDocument`](xmldocument.md) object although it is closely associated with it. It is at the “root” of a shallow tree consisting primarily of nodes representing DTD declarations. Acceptable child nodes are instances of the [`XMLDTDNode`](xmldtdnode.md) class as well as [`XMLNode`](xmlnode.md) objects representing comment nodes and processing-instruction nodes.

You create an `NSXMLDTD` object in one of three ways:

- By processing an XML document with its own internal (in-line) DTD
- By process a standalone (external) DTD
- Programmatically

Once an [`XMLDTD`](xmldtd.md) instance is in place, you can add, remove, and change the [`XMLDTDNode`](xmldtdnode.md) objects representing various DTD declarations. When you write the document out as XML, the new or modified internal DTD is included (assuming you set the DTD in the [`XMLDocument`](xmldocument.md) instance). You may also programmatically create an external DTD and write that out to its own file.

## Topics

### Initializing an NSXMLDTD Object

- [`init(contentsOf:options:)`](xmldtd/init(contentsof_options_)~d45eaa.md) — Initializes and returns an `NSXMLDTD` object created from the DTD declarations in a URL-referenced source.
- [`init(data:options:)`](xmldtd/init(data_options_)~d4c873.md) — Initializes and returns an `NSXMLDTD` object created from the DTD declarations encapsulated in an [`NSData`](nsdata.md) object

### Managing DTD Identifiers

- [`publicID`](xmldtd/publicid.md) — Returns the receiver’s public identifier.
- [`systemID`](xmldtd/systemid.md) — Returns the receiver’s system identifier.

### Manipulating Child Nodes

- [`addChild(_:)`](xmldtd/addchild(__)~e151b5.md) — Adds a child node to the end of the list of existing children.
- [`insertChild(_:at:)`](xmldtd/insertchild(__at_)~cedfe1.md) — Inserts a child node in the receiver’s list of children at a specific location in the list.
- [`insertChildren(_:at:)`](xmldtd/insertchildren(__at_)~ae41d1.md) — Inserts an array of child nodes at a specified location in the receiver’s list of children.
- [`removeChild(at:)`](xmldtd/removechild(at_)~cebde7.md) — Removes the child node at a particular location in the receiver’s list of children.
- [`replaceChild(at:with:)`](xmldtd/replacechild(at_with_)~c2361d.md) — Replaces a child at a particular index with another child.
- [`setChildren(_:)`](xmldtd/setchildren(__)~5367ad.md) — Removes all existing children of the receiver and replaces them with an array of new child nodes.

### Getting DTD Nodes by Name

- [`predefinedEntityDeclaration(forName:)`](xmldtd/predefinedentitydeclaration(forname_)~04bcc8.md) — Returns a DTD node representing the predefined entity declaration with the specified name.
- [`elementDeclaration(forName:)`](xmldtd/elementdeclaration(forname_)~c4a28a.md) — Returns the DTD node representing an element declaration for a specified element.
- [`attributeDeclaration(forName:elementName:)`](xmldtd/attributedeclaration(forname_elementname_)~ae43a6.md) — Returns the DTD node representing an attribute-list declaration for a given attribute and its element.
- [`entityDeclaration(forName:)`](xmldtd/entitydeclaration(forname_)~e55351.md) — Returns the DTD node representing the entity declaration for a specified entity.
- [`notationDeclaration(forName:)`](xmldtd/notationdeclaration(forname_)~eb9502.md) — Returns the DTD node representing the notation declaration identified by the specified notation name.

### Initializers

- [`init()`](xmldtd/init().md)
- [`init(contentsOfURL:options:)`](xmldtd/init(contentsofurl_options_)~a086c1.md)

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

- [`XMLDTDNode`](xmldtdnode.md) — A representation of element, attribute-list, entity, and notation declarations in a Document Type Definition.
- [`XMLDocument`](xmldocument.md) — An XML document as internalized into a logical tree structure.
- [`XMLElement`](xmlelement.md) — The element nodes in an XML tree structure.
- [`XMLNode`](xmlnode.md) — The nodes in the abstract, logical tree structure that represents an XML document.
