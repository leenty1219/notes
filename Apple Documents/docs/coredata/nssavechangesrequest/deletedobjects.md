---
title: "deletedObjects"
path: /documentation/coredata/nssavechangesrequest/deletedobjects
url: https://developer.apple.com/documentation/coredata/nssavechangesrequest/deletedobjects
kind: property
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# deletedObjects

*Instance Property*

The objects that were deleted in the calling context.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var deletedObjects: Set<NSManagedObject>? { get }
```

## See Also

### Getting Information about a Request

- [`insertedObjects`](insertedobjects.md) — The objects that were inserted into the calling context.
- [`updatedObjects`](updatedobjects.md) — The objects that were modified in the calling context.
- [`lockedObjects`](lockedobjects.md) — The objects that were flagged for optimistic locking on the calling context.
