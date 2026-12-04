---
title: "addChild(_:)"
path: /documentation/foundation/xmldtd/addchild(_:)
url: https://developer.apple.com/documentation/foundation/xmldtd/addchild(_:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# addChild(_:)

*Instance Method*

Adds a child node to the end of the list of existing children.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func addChild(_ child: XMLNode)
```

## Parameters

- `child`: The node object to add to the existing children.

## See Also

### Manipulating Child Nodes

- [`insertChild(_:at:)`](insertchild(__at_)~cedfe1.md) — Inserts a child node in the receiver’s list of children at a specific location in the list.
- [`insertChildren(_:at:)`](insertchildren(__at_)~ae41d1.md) — Inserts an array of child nodes at a specified location in the receiver’s list of children.
- [`removeChild(at:)`](removechild(at_)~cebde7.md) — Removes the child node at a particular location in the receiver’s list of children.
- [`replaceChild(at:with:)`](replacechild(at_with_)~c2361d.md) — Replaces a child at a particular index with another child.
- [`setChildren(_:)`](setchildren(__)~5367ad.md) — Removes all existing children of the receiver and replaces them with an array of new child nodes.
