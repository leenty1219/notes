---
title: "insertedObjects"
path: /documentation/coredata/nssavechangesrequest/insertedobjects
url: https://developer.apple.com/documentation/coredata/nssavechangesrequest/insertedobjects
kind: property
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# insertedObjects

*Instance Property*

The objects that were inserted into the calling context.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var insertedObjects: Set<NSManagedObject>? { get }
```

## See Also

### Getting Information about a Request

- [`updatedObjects`](updatedobjects.md) — The objects that were modified in the calling context.
- [`deletedObjects`](deletedobjects.md) — The objects that were deleted in the calling context.
- [`lockedObjects`](lockedobjects.md) — The objects that were flagged for optimistic locking on the calling context.
