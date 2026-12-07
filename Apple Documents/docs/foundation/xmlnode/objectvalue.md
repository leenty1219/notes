---
title: "objectValue"
path: /documentation/foundation/xmlnode/objectvalue
url: https://developer.apple.com/documentation/foundation/xmlnode/objectvalue
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# objectValue

*Instance Property*

Returns the object value of the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var objectValue: Any? { get set }
```

## Return Value

The object value of the receiver, which may be the same as the value returned by [`stringValue`](stringvalue.md). For nodes without content (for example, document nodes), this method returns the string value, or an empty string if there is no string value.

## See Also

### Managing XML Node Objects

- [`index`](index.md) — Returns the index of the receiver identifying its position relative to its sibling nodes.
- [`kind`](kind-swift.property.md) — Returns the kind of node the receiver is as a constant of type [`XMLNode.Kind`](kind-swift.enum.md).
- [`level`](level.md) — Returns the nesting level of the receiver within the tree hierarchy.
- [`name`](name.md) — Returns the name of the receiver.
- [`stringValue`](stringvalue.md) — Returns the content of the receiver as a string value.
- [`setStringValue(_:resolvingEntities:)`](setstringvalue(__resolvingentities_)~a5c96d.md) — Sets the content of the receiver as a string value and, optionally, resolves character references, predefined entities, and user-defined entities as declared in the associated DTD.
- [setURI:](../nsxmlnode-seturi.md) — Sets the URI of the receiver.
- [`uri`](uri.md) — Returns the URI associated with the receiver.
