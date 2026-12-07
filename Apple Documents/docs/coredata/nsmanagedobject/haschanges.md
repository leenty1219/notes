---
title: "hasChanges"
path: /documentation/coredata/nsmanagedobject/haschanges
url: https://developer.apple.com/documentation/coredata/nsmanagedobject/haschanges
kind: property
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# hasChanges

*Instance Property*

A Boolean value that indicates whether the managed object has been inserted, has been deleted, or has unsaved changes.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var hasChanges: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if the receiver has been inserted, has been deleted, or has unsaved changes, otherwise [`false`](../../swift/false.md). The result is the equivalent of OR-ing the values of [`isInserted`](isinserted.md), [`isDeleted`](isdeleted.md), and [`isUpdated`](isupdated.md).

## See Also

### Getting State Information

- [`managedObjectContext`](managedobjectcontext.md) — The managed object context with which the managed object is registered.
- [`isInserted`](isinserted.md) — A Boolean value that indicates whether the managed object has been inserted in a managed object context.
- [`isUpdated`](isupdated.md) — A Boolean value that indicates whether the managed object has unsaved changes.
- [`isDeleted`](isdeleted.md) — A Boolean value that indicates whether the managed object will be deleted during the next save.
- [`isFault`](isfault.md) — A Boolean value that indicates whether the managed object is a fault.
- [`faultingState`](faultingstate.md) — The faulting state of the managed object.
- [`hasFault(forRelationshipNamed:)`](hasfault(forrelationshipnamed_)~a88c43.md) — Returns a Boolean value that indicates whether the relationship for a given key is a fault.
- [`hasPersistentChangedValues`](haspersistentchangedvalues.md) — A Boolean value that indicates whether the managed object has persistent changes.
