---
title: "XMLDTDNode"
path: /documentation/foundation/xmldtdnode
url: https://developer.apple.com/documentation/foundation/xmldtdnode
kind: class
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# XMLDTDNode

*Class*

A representation of element, attribute-list, entity, and notation declarations in a Document Type Definition.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class XMLDTDNode
```

## Overview

[`XMLDTDNode`](xmldtdnode.md) objects are the sole children of a [`XMLDTD`](xmldtd.md) object (possibly along with comment nodes and processing-instruction nodes). They themselves cannot have any children.

[`XMLDTDNode`](xmldtdnode.md) objects can be of four kinds—element, attribute-list, entity, or notation declaration—and can also be of a subkind, as specified by a [`XMLDTDNode.DTDKind`](xmldtdnode/dtdkind-swift.enum.md) constant. For example, a DTD entity-declaration node could represent an unparsed entity declaration ([`XMLDTDNode.DTDKind.unparsed`](xmldtdnode/dtdkind-swift.enum/unparsed.md)) rather than a parameter entity declaration ([`XMLDTDNode.DTDKind.parameter`](xmldtdnode/dtdkind-swift.enum/parameter.md)). You can use a DTD node’s subkind to help determine how to handle the value of the node.

You can create an [`XMLDTDNode`](xmldtdnode.md) object with the [`init(xmlString:)`](xmldtdnode/init(xmlstring_)-1dyhd~1f786e.md) method, the [`XMLNode`](xmlnode.md) class method [`dtdNode(withXMLString:)`](xmlnode/dtdnode(withxmlstring_)~9101cb.md), or with the [`XMLNode`](xmlnode.md) initializer [`init(kind:options:)`](xmlnode/init(kind_options_)~12436b.md) (in the latter method supplying the appropriate [`XMLNode.Kind`](xmlnode/kind-swift.enum.md) constant).

Setting the object value or string value of an [`XMLDTDNode`](xmldtdnode.md) objects affects different parts of different kinds of declaration. See the related programming topic for more information.

## Topics

### Initializing an NSXMLDTDNode Object

- [`init(xmlString:)`](xmldtdnode/init(xmlstring_)-1dyhd~1f786e.md) — Returns an `NSXMLDTDNode` object initialized with the DTD declaration in a given string.

### Managing the DTD Node Kind

- [`dtdKind`](xmldtdnode/dtdkind-swift.property.md) — Returns the receiver’s DTD kind.

### Managing DTD Identifiers

- [`isExternal`](xmldtdnode/isexternal.md) — True if the system id is set. Valid for entities and notations.
- [`notationName`](xmldtdnode/notationname.md) — Returns the name of the notation associated with the receiver.
- [`publicID`](xmldtdnode/publicid.md) — Returns the public identifier associated with the receiver.
- [`systemID`](xmldtdnode/systemid.md) — Returns the system identifier associated with the receiver.

### Constants

- [`XMLDTDNode.DTDKind`](xmldtdnode/dtdkind-swift.enum.md) — The type defined for the constants that specify the kind and subkind of DTD declaration represented by an `NSXMLDTDNode` object. You set the DTD-node kind using the doc:nsxmldtdnode/1806486-setdtdkind method.
- [DTD Node Kind Constants](dtd_node_kind_constants.md) — Constants that specify the kind and subkind of DTD declaration represented by an `NSXMLDTDNode` object. You set the DTD-node kind using the doc:nsxmldtdnode/1806486-setdtdkind method.

### Initializers

- [`init()`](xmldtdnode/init().md)
- [`init(XMLString:)`](xmldtdnode/init(xmlstring_)-1bnga~223551.md)
- [`init(kind:options:)`](xmldtdnode/init(kind_options_)~12436b.md)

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
- [`XMLDocument`](xmldocument.md) — An XML document as internalized into a logical tree structure.
- [`XMLElement`](xmlelement.md) — The element nodes in an XML tree structure.
- [`XMLNode`](xmlnode.md) — The nodes in the abstract, logical tree structure that represents an XML document.
