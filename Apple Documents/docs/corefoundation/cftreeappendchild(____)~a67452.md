---
title: "CFTreeAppendChild(_:_:)"
path: /documentation/corefoundation/cftreeappendchild(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cftreeappendchild(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTreeAppendChild(_:_:)

*Function*

Adds a new child to a tree as the last in its list of children.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFTreeAppendChild(_ tree: CFTree!, _ newChild: CFTree!)
```

## Parameters

- `tree`: The tree to which to add `newChild`.
- `newChild`: The child tree to add to `tree`. If this parameter is a tree which is already a child of any other tree, the behavior is undefined.

## Discussion

When a child tree is added to another tree, the child tree is retained by its new parent.

## See Also

### Modifying a Tree

- [`CFTreeInsertSibling(_:_:)`](cftreeinsertsibling(____)~a16df7.md) — Inserts a new sibling after a given tree.
- [`CFTreeRemoveAllChildren(_:)`](cftreeremoveallchildren(__)~91fd7b.md) — Removes all the children of a tree.
- [`CFTreePrependChild(_:_:)`](cftreeprependchild(____)~8c09fa.md) — Adds a new child to the specified tree as the first in its list of children.
- [`CFTreeRemove(_:)`](cftreeremove(__)~6fea80.md) — Removes a tree from its parent.
- [`CFTreeSetContext(_:_:)`](cftreesetcontext(____)~8a6fb5.md) — Replaces the context of a tree by releasing the old information pointer and retaining the new one.
