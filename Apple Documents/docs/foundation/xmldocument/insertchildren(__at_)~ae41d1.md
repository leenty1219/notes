---
title: "insertChildren(_:at:)"
path: /documentation/foundation/xmldocument/insertchildren(_:at:)
url: https://developer.apple.com/documentation/foundation/xmldocument/insertchildren(_:at:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# insertChildren(_:at:)

*Instance Method*

Inserts an array of children at a specified position in the receiver’s array of children.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func insertChildren(_ children: [XMLNode], at index: Int)
```

## Parameters

- `children`: An array of [`XMLNode`](../xmlnode.md) objects representing comments, processing instructions, or the root element.
- `index`: An integer identifying the location in the receiver’s children array for insertion. The indexes of children after the new child are increased by `[children count`]. If `index` is less than zero or greater than the number of children, an out-of-bounds exception is raised.

## See Also

### Adding and Removing Child Nodes

- [`addChild(_:)`](addchild(__)~e151b5.md) — Adds a child node after the last of the receiver’s existing children.
- [`insertChild(_:at:)`](insertchild(__at_)~cedfe1.md) — Inserts a node object at specified position in the receiver’s array of children.
- [`removeChild(at:)`](removechild(at_)~cebde7.md) — Removes the child node of the receiver located at a specified position in its array of children.
- [`replaceChild(at:with:)`](replacechild(at_with_)~c2361d.md) — Replaces the child node of the receiver located at a specified position in its array of children with another node.
- [`setChildren(_:)`](setchildren(__)~5367ad.md) — Sets the child nodes of the receiver.
