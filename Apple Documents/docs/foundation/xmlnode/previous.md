---
title: "previous"
path: /documentation/foundation/xmlnode/previous
url: https://developer.apple.com/documentation/foundation/xmlnode/previous
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# previous

*Instance Property*

Returns the previous `NSXMLNode` object in document order.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
@NSCopying var previous: XMLNode? { get }
```

## Discussion

You use this method to “walk” backward through the tree structure representing an XML document or document section. (Use [`next`](next.md) to traverse the tree in the opposite direction.) Document order is the natural order that XML constructs appear in markup text. If you send this message to the first node in the tree (that is, the root element), `nil` is returned. `NSXMLNode` bypasses namespace and attribute nodes when it traverses a tree in document order.

## See Also

### Navigating the Tree of Nodes

- [`rootDocument`](rootdocument.md) — Returns the [`XMLDocument`](../xmldocument.md) object containing the root element and representing the XML document as a whole.
- [`parent`](parent.md) — Returns the parent node of the receiver.
- [`child(at:)`](child(at_)~4fbdfe.md) — Returns the child node of the receiver at the specified location.
- [`childCount`](childcount.md) — Returns the number of child nodes the receiver has.
- [`children`](children.md) — Returns an immutable array containing the child nodes of the receiver (as `NSXMLNode` objects).
- [`next`](next.md) — Returns the next `NSXMLNode` object in document order.
- [`nextSibling`](nextsibling.md) — Returns the next `NSXMLNode` object that is a sibling node to the receiver.
- [`previousSibling`](previoussibling.md) — Returns the previous `NSXMLNode` object that is a sibling node to the receiver.
- [`detach()`](detach().md) — Detaches the receiver from its parent node.
