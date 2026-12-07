---
title: "undoCount"
path: /documentation/foundation/undomanager/undocount
url: https://developer.apple.com/documentation/foundation/undomanager/undocount
kind: property
module: Foundation
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# undoCount

*Instance Property*

The number of times you can invoke undo before there are no actions left to undo.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```swift
var undoCount: Int { get }
```

## Discussion

A nonzero value doesn’t imply you can safely invoke [`undo()`](undo().md) immediately, because you may have to close open undo groups first.

## See Also

### Managing undo and redo stack depth

- [`levelsOfUndo`](levelsofundo.md) — The maximum number of top-level undo groups the undo manager holds.
- [`redoCount`](redocount.md) — The number of times you can invoke redo before there are no actions left to redo.
