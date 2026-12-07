---
title: "insertChild(_:at:)"
path: /documentation/foundation/xmldocument/insertchild(_:at:)
url: https://developer.apple.com/documentation/foundation/xmldocument/insertchild(_:at:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# insertChild(_:at:)

*Instance Method*

Inserts a node object at specified position in the receiver’s array of children.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func insertChild(_ child: XMLNode, at index: Int)
```

## Parameters

- `child`: The [`XMLNode`](../xmlnode.md) object to be inserted. The added node must be an `NSXMLNode` object representing a comment, processing instruction, or the root element.
- `index`: An integer specifying the index of the children array to insert `child`. The indexes of children after the new child are incremented. If `index` is less than zero or greater than the number of children, an out-of-bounds exception is raised.

## See Also

### Adding and Removing Child Nodes

- [`addChild(_:)`](addchild(__)~e151b5.md) — Adds a child node after the last of the receiver’s existing children.
- [`insertChildren(_:at:)`](insertchildren(__at_)~ae41d1.md) — Inserts an array of children at a specified position in the receiver’s array of children.
- [`removeChild(at:)`](removechild(at_)~cebde7.md) — Removes the child node of the receiver located at a specified position in its array of children.
- [`replaceChild(at:with:)`](replacechild(at_with_)~c2361d.md) — Replaces the child node of the receiver located at a specified position in its array of children with another node.
- [`setChildren(_:)`](setchildren(__)~5367ad.md) — Sets the child nodes of the receiver.
