---
title: "index"
path: /documentation/foundation/xmlnode/index
url: https://developer.apple.com/documentation/foundation/xmlnode/index
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# index

*Instance Property*

Returns the index of the receiver identifying its position relative to its sibling nodes.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var index: Int { get }
```

## Return Value

An integer that is the index of the receiver relative to its sibling nodes.

## Discussion

The first child node of a parent has an index of zero.

## See Also

### Related Documentation

- [`child(at:)`](child(at_)~4fbdfe.md) — Returns the child node of the receiver at the specified location.

### Managing XML Node Objects

- [`kind`](kind-swift.property.md) — Returns the kind of node the receiver is as a constant of type [`XMLNode.Kind`](kind-swift.enum.md).
- [`level`](level.md) — Returns the nesting level of the receiver within the tree hierarchy.
- [`name`](name.md) — Returns the name of the receiver.
- [`objectValue`](objectvalue.md) — Returns the object value of the receiver.
- [`stringValue`](stringvalue.md) — Returns the content of the receiver as a string value.
- [`setStringValue(_:resolvingEntities:)`](setstringvalue(__resolvingentities_)~a5c96d.md) — Sets the content of the receiver as a string value and, optionally, resolves character references, predefined entities, and user-defined entities as declared in the associated DTD.
- [setURI:](../nsxmlnode-seturi.md) — Sets the URI of the receiver.
- [`uri`](uri.md) — Returns the URI associated with the receiver.
