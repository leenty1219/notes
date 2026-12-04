---
title: "CFTreeGetChildren(_:_:)"
path: /documentation/corefoundation/cftreegetchildren(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cftreegetchildren(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTreeGetChildren(_:_:)

*Function*

Fills a buffer with children from the tree.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFTreeGetChildren(_ tree: CFTree!, _ children: UnsafeMutablePointer<Unmanaged<CFTree>?>!)
```

## Parameters

- `tree`: The tree to examine.
- `children`: The C array of pointer-sized values to be filled with the children from `tree`. This value must be a valid pointer to a C array of at least the size of the number of children in `tree`. Use the [`CFTreeGetChildCount(_:)`](cftreegetchildcount(__)~21c478.md) function to obtain the number of children in `tree`. You are responsible for retaining and releasing the returned objects as needed.

## See Also

### Examining a Tree

- [`CFTreeFindRoot(_:)`](cftreefindroot(__)~7459f6.md) — Returns the root tree of a given tree.
- [`CFTreeGetChildAtIndex(_:_:)`](cftreegetchildatindex(____)~4b5554.md) — Returns the child of a tree at the specified index.
- [`CFTreeGetChildCount(_:)`](cftreegetchildcount(__)~21c478.md) — Returns the number of children in a tree.
- [`CFTreeGetContext(_:_:)`](cftreegetcontext(____)~802cb6.md) — Returns the context of the specified tree.
- [`CFTreeGetFirstChild(_:)`](cftreegetfirstchild(__)~d5ddf2.md) — Returns the first child of a tree.
- [`CFTreeGetNextSibling(_:)`](cftreegetnextsibling(__)~d69610.md) — Returns the next sibling, adjacent to a given tree, in the parent’s children list.
- [`CFTreeGetParent(_:)`](cftreegetparent(__)~d15f63.md) — Returns the parent of a given tree.
