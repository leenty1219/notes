---
title: "CFTreeGetChildCount(_:)"
path: /documentation/corefoundation/cftreegetchildcount(_:)
url: https://developer.apple.com/documentation/corefoundation/cftreegetchildcount(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTreeGetChildCount(_:)

*Function*

Returns the number of children in a tree.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFTreeGetChildCount(_ tree: CFTree!) -> CFIndex
```

## Parameters

- `tree`: The tree to examine.

## Return Value

The number of children in `tree`.

## See Also

### Examining a Tree

- [`CFTreeFindRoot(_:)`](cftreefindroot(__)~7459f6.md) — Returns the root tree of a given tree.
- [`CFTreeGetChildAtIndex(_:_:)`](cftreegetchildatindex(____)~4b5554.md) — Returns the child of a tree at the specified index.
- [`CFTreeGetChildren(_:_:)`](cftreegetchildren(____)~9de55c.md) — Fills a buffer with children from the tree.
- [`CFTreeGetContext(_:_:)`](cftreegetcontext(____)~802cb6.md) — Returns the context of the specified tree.
- [`CFTreeGetFirstChild(_:)`](cftreegetfirstchild(__)~d5ddf2.md) — Returns the first child of a tree.
- [`CFTreeGetNextSibling(_:)`](cftreegetnextsibling(__)~d69610.md) — Returns the next sibling, adjacent to a given tree, in the parent’s children list.
- [`CFTreeGetParent(_:)`](cftreegetparent(__)~d15f63.md) — Returns the parent of a given tree.
