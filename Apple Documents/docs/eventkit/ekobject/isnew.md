---
title: "isNew"
path: /documentation/eventkit/ekobject/isnew
url: https://developer.apple.com/documentation/eventkit/ekobject/isnew
kind: property
module: EventKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 6.0+"
---

# isNew

*Instance Property*

A Boolean value that indicates whether this object has ever been saved.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 6.0+

```swift
var isNew: Bool { get }
```

## Discussion

The value of this property is [`true`](../../swift/true.md) if the object hasn’t been saved; otherwise, [`false`](../../swift/false.md).

## See Also

### Saving and Restoring State

- [`hasChanges`](haschanges.md) — Returns whether this object or any of the objects it contains has uncommitted changes.
- [`refresh()`](refresh().md) — Merges changes to this object with the latest saved values.
- [`reset()`](reset().md) — Returns this object to its saved state.
- [`rollback()`](rollback().md) — Rolls back the property values of this object to its original state when it was first fetched.
