---
title: "insertChildren(_:at:)"
path: /documentation/foundation/xmldtd/insertchildren(_:at:)
url: https://developer.apple.com/documentation/foundation/xmldtd/insertchildren(_:at:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# insertChildren(_:at:)

*Instance Method*

Inserts an array of child nodes at a specified location in the receiver’s list of children.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func insertChildren(_ children: [XMLNode], at index: Int)
```

## Parameters

- `children`: An array of [`XMLNode`](../xmlnode.md) objects to insert as children of the receiver.
- `index`: An integer identifying the location in the list of current children to make the insertion. The indices of subsequent children in the list are incremented by the number of inserted children.

## See Also

### Manipulating Child Nodes

- [`addChild(_:)`](addchild(__)~e151b5.md) — Adds a child node to the end of the list of existing children.
- [`insertChild(_:at:)`](insertchild(__at_)~cedfe1.md) — Inserts a child node in the receiver’s list of children at a specific location in the list.
- [`removeChild(at:)`](removechild(at_)~cebde7.md) — Removes the child node at a particular location in the receiver’s list of children.
- [`replaceChild(at:with:)`](replacechild(at_with_)~c2361d.md) — Replaces a child at a particular index with another child.
- [`setChildren(_:)`](setchildren(__)~5367ad.md) — Removes all existing children of the receiver and replaces them with an array of new child nodes.
