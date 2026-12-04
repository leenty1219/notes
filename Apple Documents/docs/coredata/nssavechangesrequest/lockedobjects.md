---
title: "lockedObjects"
path: /documentation/coredata/nssavechangesrequest/lockedobjects
url: https://developer.apple.com/documentation/coredata/nssavechangesrequest/lockedobjects
kind: property
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# lockedObjects

*Instance Property*

The objects that were flagged for optimistic locking on the calling context.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var lockedObjects: Set<NSManagedObject>? { get }
```

## Discussion

Objects are flagged for optimistic locking with [`detectConflicts(for:)`](../nsmanagedobjectcontext/detectconflicts(for_)~72de1a.md).

## See Also

### Getting Information about a Request

- [`insertedObjects`](insertedobjects.md) — The objects that were inserted into the calling context.
- [`updatedObjects`](updatedobjects.md) — The objects that were modified in the calling context.
- [`deletedObjects`](deletedobjects.md) — The objects that were deleted in the calling context.
