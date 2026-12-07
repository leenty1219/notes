---
title: "CFTreeSortChildren(_:_:_:)"
path: /documentation/corefoundation/cftreesortchildren(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cftreesortchildren(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTreeSortChildren(_:_:_:)

*Function*

Sorts the immediate children of a tree using a specified comparator function.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFTreeSortChildren(_ tree: CFTree!, _ comparator: CFComparatorFunction!, _ context: UnsafeMutableRawPointer!)
```

## Parameters

- `tree`: The tree to sort.
- `comparator`: The function with a comparator function type signature which is used in the sort operation to compare children of the tree. The children of the tree are sorted from least to greatest according to this function.
- `context`: A pointer-sized program-defined value that is passed to the comparator function, but is otherwise unused by this function.

## Discussion

Note that the comparator only operates one level deep and does not operate on descendants further removed than the immediate children of a tree node.
