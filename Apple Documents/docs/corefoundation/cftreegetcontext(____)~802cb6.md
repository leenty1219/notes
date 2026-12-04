---
title: "CFTreeGetContext(_:_:)"
path: /documentation/corefoundation/cftreegetcontext(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cftreegetcontext(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTreeGetContext(_:_:)

*Function*

Returns the context of the specified tree.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFTreeGetContext(_ tree: CFTree!, _ context: UnsafeMutablePointer<CFTreeContext>!)
```

## Parameters

- `tree`: The tree to examine.
- `context`: The [`CFTreeContext`](cftreecontext.md) structure to be filled in with the context of the specified tree. This value must be a valid C pointer to a [`CFTreeContext`](cftreecontext.md) structure-sized block of storage. If the version number of the storage is not a valid [`CFTreeContext`](cftreecontext.md) structure version number, the result is undefined.

## See Also

### Examining a Tree

- [`CFTreeFindRoot(_:)`](cftreefindroot(__)~7459f6.md) — Returns the root tree of a given tree.
- [`CFTreeGetChildAtIndex(_:_:)`](cftreegetchildatindex(____)~4b5554.md) — Returns the child of a tree at the specified index.
- [`CFTreeGetChildCount(_:)`](cftreegetchildcount(__)~21c478.md) — Returns the number of children in a tree.
- [`CFTreeGetChildren(_:_:)`](cftreegetchildren(____)~9de55c.md) — Fills a buffer with children from the tree.
- [`CFTreeGetFirstChild(_:)`](cftreegetfirstchild(__)~d5ddf2.md) — Returns the first child of a tree.
- [`CFTreeGetNextSibling(_:)`](cftreegetnextsibling(__)~d69610.md) — Returns the next sibling, adjacent to a given tree, in the parent’s children list.
- [`CFTreeGetParent(_:)`](cftreegetparent(__)~d15f63.md) — Returns the parent of a given tree.
