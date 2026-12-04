---
title: "level"
path: /documentation/foundation/xmlnode/level
url: https://developer.apple.com/documentation/foundation/xmlnode/level
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# level

*Instance Property*

Returns the nesting level of the receiver within the tree hierarchy.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var level: Int { get }
```

## Return Value

An integer indicating a nesting level.

## Discussion

The root element of a document has a nesting level of one.

## See Also

### Managing XML Node Objects

- [`index`](index.md) — Returns the index of the receiver identifying its position relative to its sibling nodes.
- [`kind`](kind-swift.property.md) — Returns the kind of node the receiver is as a constant of type [`XMLNode.Kind`](kind-swift.enum.md).
- [`name`](name.md) — Returns the name of the receiver.
- [`objectValue`](objectvalue.md) — Returns the object value of the receiver.
- [`stringValue`](stringvalue.md) — Returns the content of the receiver as a string value.
- [`setStringValue(_:resolvingEntities:)`](setstringvalue(__resolvingentities_)~a5c96d.md) — Sets the content of the receiver as a string value and, optionally, resolves character references, predefined entities, and user-defined entities as declared in the associated DTD.
- [setURI:](../nsxmlnode-seturi.md) — Sets the URI of the receiver.
- [`uri`](uri.md) — Returns the URI associated with the receiver.
