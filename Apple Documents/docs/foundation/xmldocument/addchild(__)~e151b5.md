---
title: "addChild(_:)"
path: /documentation/foundation/xmldocument/addchild(_:)
url: https://developer.apple.com/documentation/foundation/xmldocument/addchild(_:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# addChild(_:)

*Instance Method*

Adds a child node after the last of the receiver’s existing children.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func addChild(_ child: XMLNode)
```

## Parameters

- `child`: The [`XMLNode`](../xmlnode.md) object to be added.

## See Also

### Adding and Removing Child Nodes

- [`insertChild(_:at:)`](insertchild(__at_)~cedfe1.md) — Inserts a node object at specified position in the receiver’s array of children.
- [`insertChildren(_:at:)`](insertchildren(__at_)~ae41d1.md) — Inserts an array of children at a specified position in the receiver’s array of children.
- [`removeChild(at:)`](removechild(at_)~cebde7.md) — Removes the child node of the receiver located at a specified position in its array of children.
- [`replaceChild(at:with:)`](replacechild(at_with_)~c2361d.md) — Replaces the child node of the receiver located at a specified position in its array of children with another node.
- [`setChildren(_:)`](setchildren(__)~5367ad.md) — Sets the child nodes of the receiver.
