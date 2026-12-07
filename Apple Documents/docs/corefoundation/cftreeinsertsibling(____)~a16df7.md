---
title: "CFTreeInsertSibling(_:_:)"
path: /documentation/corefoundation/cftreeinsertsibling(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cftreeinsertsibling(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTreeInsertSibling(_:_:)

*Function*

Inserts a new sibling after a given tree.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFTreeInsertSibling(_ tree: CFTree!, _ newSibling: CFTree!)
```

## Parameters

- `tree`: The tree after which to insert `newSibling`. `tree` must have a parent.
- `newSibling`: The sibling to add. `newSibling` must not have a parent.

## Discussion

When a child tree is added to another tree, the child tree is retained by its new parent.

If you want to manipulate an existing tree structure, since `newSibling` must not have a parent you need to remove a tree from its parent in order to move it to a new position. If you do this, you should retain the tree before you actually remove it from its parent (see [`CFTreeRemove(_:)`](cftreeremove(__)~6fea80.md)).

## See Also

### Modifying a Tree

- [`CFTreeAppendChild(_:_:)`](cftreeappendchild(____)~a67452.md) — Adds a new child to a tree as the last in its list of children.
- [`CFTreeRemoveAllChildren(_:)`](cftreeremoveallchildren(__)~91fd7b.md) — Removes all the children of a tree.
- [`CFTreePrependChild(_:_:)`](cftreeprependchild(____)~8c09fa.md) — Adds a new child to the specified tree as the first in its list of children.
- [`CFTreeRemove(_:)`](cftreeremove(__)~6fea80.md) — Removes a tree from its parent.
- [`CFTreeSetContext(_:_:)`](cftreesetcontext(____)~8a6fb5.md) — Replaces the context of a tree by releasing the old information pointer and retaining the new one.
