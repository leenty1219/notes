---
title: "conflictingSnapshots"
path: /documentation/coredata/nsconstraintconflict/conflictingsnapshots
url: https://developer.apple.com/documentation/coredata/nsconstraintconflict/conflictingsnapshots
kind: property
module: Core Data
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# conflictingSnapshots

*Instance Property*

The original property values of objects in violation of the constraint.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var conflictingSnapshots: [[AnyHashable : Any]] { get }
```

## See Also

### Inspecting a Conflict

- [`conflictingObjects`](conflictingobjects.md) — The managed objects that are in conflict.
- [`constraint`](constraint.md) — The constraint that has been violated.
- [`constraintValues`](constraintvalues.md) — The values that the conflicting objects had when the conflict was created.
- [`databaseObject`](databaseobject.md) — The object whose database row is using constraint values.
- [`databaseSnapshot`](databasesnapshot.md) — The values currently stored in the database.
