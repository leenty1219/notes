---
title: "hasChanges"
path: /documentation/eventkit/ekobject/haschanges
url: https://developer.apple.com/documentation/eventkit/ekobject/haschanges
kind: property
module: EventKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 6.0+"
---

# hasChanges

*Instance Property*

Returns whether this object or any of the objects it contains has uncommitted changes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 6.0+

```swift
var hasChanges: Bool { get }
```

## Return Value

Returns [`true`](../../swift/true.md) if there are uncommitted changes; otherwise, [`false`](../../swift/false.md).

## See Also

### Saving and Restoring State

- [`isNew`](isnew.md) — A Boolean value that indicates whether this object has ever been saved.
- [`refresh()`](refresh().md) — Merges changes to this object with the latest saved values.
- [`reset()`](reset().md) — Returns this object to its saved state.
- [`rollback()`](rollback().md) — Rolls back the property values of this object to its original state when it was first fetched.
