---
title: "rootDocument"
path: /documentation/foundation/xmlnode/rootdocument
url: https://developer.apple.com/documentation/foundation/xmlnode/rootdocument
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# rootDocument

*Instance Property*

Returns the [`XMLDocument`](../xmldocument.md) object containing the root element and representing the XML document as a whole.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var rootDocument: XMLDocument? { get }
```

## Discussion

If the receiver is a standalone node (that is, a node at the head of a detached branch of the tree), this method returns `nil`.

## See Also

### Navigating the Tree of Nodes

- [`parent`](parent.md) — Returns the parent node of the receiver.
- [`child(at:)`](child(at_)~4fbdfe.md) — Returns the child node of the receiver at the specified location.
- [`childCount`](childcount.md) — Returns the number of child nodes the receiver has.
- [`children`](children.md) — Returns an immutable array containing the child nodes of the receiver (as `NSXMLNode` objects).
- [`next`](next.md) — Returns the next `NSXMLNode` object in document order.
- [`nextSibling`](nextsibling.md) — Returns the next `NSXMLNode` object that is a sibling node to the receiver.
- [`previous`](previous.md) — Returns the previous `NSXMLNode` object in document order.
- [`previousSibling`](previoussibling.md) — Returns the previous `NSXMLNode` object that is a sibling node to the receiver.
- [`detach()`](detach().md) — Detaches the receiver from its parent node.
