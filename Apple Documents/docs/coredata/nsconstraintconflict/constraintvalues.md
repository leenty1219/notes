---
title: "constraintValues"
path: /documentation/coredata/nsconstraintconflict/constraintvalues
url: https://developer.apple.com/documentation/coredata/nsconstraintconflict/constraintvalues
kind: property
module: Core Data
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# constraintValues

*Instance Property*

The values that the conflicting objects had when the conflict was created.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var constraintValues: [String : Any] { get }
```

## See Also

### Inspecting a Conflict

- [`conflictingObjects`](conflictingobjects.md) — The managed objects that are in conflict.
- [`conflictingSnapshots`](conflictingsnapshots.md) — The original property values of objects in violation of the constraint.
- [`constraint`](constraint.md) — The constraint that has been violated.
- [`databaseObject`](databaseobject.md) — The object whose database row is using constraint values.
- [`databaseSnapshot`](databasesnapshot.md) — The values currently stored in the database.
