---
title: "redoCount"
path: /documentation/foundation/undomanager/redocount
url: https://developer.apple.com/documentation/foundation/undomanager/redocount
kind: property
module: Foundation
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# redoCount

*Instance Property*

The number of times you can invoke redo before there are no actions left to redo.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```swift
var redoCount: Int { get }
```

## See Also

### Managing undo and redo stack depth

- [`levelsOfUndo`](levelsofundo.md) — The maximum number of top-level undo groups the undo manager holds.
- [`undoCount`](undocount.md) — The number of times you can invoke undo before there are no actions left to undo.
