---
title: "CFTreeRemoveAllChildren(_:)"
path: /documentation/corefoundation/cftreeremoveallchildren(_:)
url: https://developer.apple.com/documentation/corefoundation/cftreeremoveallchildren(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTreeRemoveAllChildren(_:)

*Function*

Removes all the children of a tree.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFTreeRemoveAllChildren(_ tree: CFTree!)
```

## Parameters

- `tree`: The tree to modify.

## See Also

### Modifying a Tree

- [`CFTreeAppendChild(_:_:)`](cftreeappendchild(____)~a67452.md) — Adds a new child to a tree as the last in its list of children.
- [`CFTreeInsertSibling(_:_:)`](cftreeinsertsibling(____)~a16df7.md) — Inserts a new sibling after a given tree.
- [`CFTreePrependChild(_:_:)`](cftreeprependchild(____)~8c09fa.md) — Adds a new child to the specified tree as the first in its list of children.
- [`CFTreeRemove(_:)`](cftreeremove(__)~6fea80.md) — Removes a tree from its parent.
- [`CFTreeSetContext(_:_:)`](cftreesetcontext(____)~8a6fb5.md) — Replaces the context of a tree by releasing the old information pointer and retaining the new one.
