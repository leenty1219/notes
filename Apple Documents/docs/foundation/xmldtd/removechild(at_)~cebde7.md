---
title: "removeChild(at:)"
path: /documentation/foundation/xmldtd/removechild(at:)
url: https://developer.apple.com/documentation/foundation/xmldtd/removechild(at:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# removeChild(at:)

*Instance Method*

Removes the child node at a particular location in the receiver’s list of children.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func removeChild(at index: Int)
```

## Parameters

- `index`: An integer identifying the child node to remove. The indices of subsequent children in the list are decremented by one.

## Discussion

The removed child node is released.

## See Also

### Manipulating Child Nodes

- [`addChild(_:)`](addchild(__)~e151b5.md) — Adds a child node to the end of the list of existing children.
- [`insertChild(_:at:)`](insertchild(__at_)~cedfe1.md) — Inserts a child node in the receiver’s list of children at a specific location in the list.
- [`insertChildren(_:at:)`](insertchildren(__at_)~ae41d1.md) — Inserts an array of child nodes at a specified location in the receiver’s list of children.
- [`replaceChild(at:with:)`](replacechild(at_with_)~c2361d.md) — Replaces a child at a particular index with another child.
- [`setChildren(_:)`](setchildren(__)~5367ad.md) — Removes all existing children of the receiver and replaces them with an array of new child nodes.
