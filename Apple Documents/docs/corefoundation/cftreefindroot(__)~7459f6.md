---
title: "CFTreeFindRoot(_:)"
path: /documentation/corefoundation/cftreefindroot(_:)
url: https://developer.apple.com/documentation/corefoundation/cftreefindroot(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTreeFindRoot(_:)

*Function*

Returns the root tree of a given tree.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFTreeFindRoot(_ tree: CFTree!) -> CFTree!
```

## Parameters

- `tree`: The tree to examine.

## Return Value

The root of `tree` where root is defined as a tree without a parent. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## See Also

### Examining a Tree

- [`CFTreeGetChildAtIndex(_:_:)`](cftreegetchildatindex(____)~4b5554.md) — Returns the child of a tree at the specified index.
- [`CFTreeGetChildCount(_:)`](cftreegetchildcount(__)~21c478.md) — Returns the number of children in a tree.
- [`CFTreeGetChildren(_:_:)`](cftreegetchildren(____)~9de55c.md) — Fills a buffer with children from the tree.
- [`CFTreeGetContext(_:_:)`](cftreegetcontext(____)~802cb6.md) — Returns the context of the specified tree.
- [`CFTreeGetFirstChild(_:)`](cftreegetfirstchild(__)~d5ddf2.md) — Returns the first child of a tree.
- [`CFTreeGetNextSibling(_:)`](cftreegetnextsibling(__)~d69610.md) — Returns the next sibling, adjacent to a given tree, in the parent’s children list.
- [`CFTreeGetParent(_:)`](cftreegetparent(__)~d15f63.md) — Returns the parent of a given tree.
