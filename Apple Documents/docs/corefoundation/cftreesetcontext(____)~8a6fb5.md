---
title: "CFTreeSetContext(_:_:)"
path: /documentation/corefoundation/cftreesetcontext(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cftreesetcontext(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTreeSetContext(_:_:)

*Function*

Replaces the context of a tree by releasing the old information pointer and retaining the new one.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFTreeSetContext(_ tree: CFTree!, _ context: UnsafePointer<CFTreeContext>!)
```

## Parameters

- `tree`: The tree to modify.
- `context`: The [`CFTreeContext`](cftreecontext.md) structure to be copied and used as the context of the new tree. The information pointer will be retained by the tree if a retain function is provided. If this value is not a valid C pointer to a [`CFTreeContext`](cftreecontext.md) structure-sized block of storage, the result is undefined. If the version number of the storage is not a valid [`CFTreeContext`](cftreecontext.md) version number, the result is undefined.

## See Also

### Modifying a Tree

- [`CFTreeAppendChild(_:_:)`](cftreeappendchild(____)~a67452.md) — Adds a new child to a tree as the last in its list of children.
- [`CFTreeInsertSibling(_:_:)`](cftreeinsertsibling(____)~a16df7.md) — Inserts a new sibling after a given tree.
- [`CFTreeRemoveAllChildren(_:)`](cftreeremoveallchildren(__)~91fd7b.md) — Removes all the children of a tree.
- [`CFTreePrependChild(_:_:)`](cftreeprependchild(____)~8c09fa.md) — Adds a new child to the specified tree as the first in its list of children.
- [`CFTreeRemove(_:)`](cftreeremove(__)~6fea80.md) — Removes a tree from its parent.
