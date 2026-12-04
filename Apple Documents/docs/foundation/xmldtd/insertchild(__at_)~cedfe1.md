---
title: "insertChild(_:at:)"
path: /documentation/foundation/xmldtd/insertchild(_:at:)
url: https://developer.apple.com/documentation/foundation/xmldtd/insertchild(_:at:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# insertChild(_:at:)

*Instance Method*

Inserts a child node in the receiver’s list of children at a specific location in the list.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func insertChild(_ child: XMLNode, at index: Int)
```

## Parameters

- `child`: An XML-node object that represents the child to insert.
- `index`: An integer identifying the location in the receiver’s list of children to insert `child`. The indices of subsequent children in the list are incremented by one.

## See Also

### Manipulating Child Nodes

- [`addChild(_:)`](addchild(__)~e151b5.md) — Adds a child node to the end of the list of existing children.
- [`insertChildren(_:at:)`](insertchildren(__at_)~ae41d1.md) — Inserts an array of child nodes at a specified location in the receiver’s list of children.
- [`removeChild(at:)`](removechild(at_)~cebde7.md) — Removes the child node at a particular location in the receiver’s list of children.
- [`replaceChild(at:with:)`](replacechild(at_with_)~c2361d.md) — Replaces a child at a particular index with another child.
- [`setChildren(_:)`](setchildren(__)~5367ad.md) — Removes all existing children of the receiver and replaces them with an array of new child nodes.
