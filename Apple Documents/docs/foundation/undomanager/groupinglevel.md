---
title: "groupingLevel"
path: /documentation/foundation/undomanager/groupinglevel
url: https://developer.apple.com/documentation/foundation/undomanager/groupinglevel
kind: property
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# groupingLevel

*Instance Property*

The number of nested undo groups (or redo groups, if redo is the most recent operation) in the current event loop.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var groupingLevel: Int { get }
```

## Discussion

An integer indicating the number of nested groups. If 0 is returned, there is no open undo or redo group.

## See Also

### Related Documentation

- [`levelsOfUndo`](levelsofundo.md) — The maximum number of top-level undo groups the undo manager holds.

### Creating undo groups

- [`beginUndoGrouping()`](beginundogrouping().md) — Marks the beginning of an undo group.
- [`endUndoGrouping()`](endundogrouping().md) — Marks the end of an undo group.
- [`groupsByEvent`](groupsbyevent.md) — A Boolean value that indicates whether the manager automatically creates undo groups around each pass of the run loop.
