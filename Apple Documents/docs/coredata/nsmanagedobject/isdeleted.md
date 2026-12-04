---
title: "isDeleted"
path: /documentation/coredata/nsmanagedobject/isdeleted
url: https://developer.apple.com/documentation/coredata/nsmanagedobject/isdeleted
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# isDeleted

*Instance Property*

A Boolean value that indicates whether the managed object will be deleted during the next save.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var isDeleted: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if Core Data will ask the persistent store to delete the object during the next save operation, otherwise [`false`](../../swift/false.md). It may return [`false`](../../swift/false.md) at other times, particularly after the object has been deleted. The immediacy with which it will stop returning [`true`](../../swift/true.md) depends on where the object is in the process of being deleted.

If the receiver is a fault, accessing this property does not cause it to fire.

## See Also

### Getting State Information

- [`managedObjectContext`](managedobjectcontext.md) — The managed object context with which the managed object is registered.
- [`hasChanges`](haschanges.md) — A Boolean value that indicates whether the managed object has been inserted, has been deleted, or has unsaved changes.
- [`isInserted`](isinserted.md) — A Boolean value that indicates whether the managed object has been inserted in a managed object context.
- [`isUpdated`](isupdated.md) — A Boolean value that indicates whether the managed object has unsaved changes.
- [`isFault`](isfault.md) — A Boolean value that indicates whether the managed object is a fault.
- [`faultingState`](faultingstate.md) — The faulting state of the managed object.
- [`hasFault(forRelationshipNamed:)`](hasfault(forrelationshipnamed_)~a88c43.md) — Returns a Boolean value that indicates whether the relationship for a given key is a fault.
- [`hasPersistentChangedValues`](haspersistentchangedvalues.md) — A Boolean value that indicates whether the managed object has persistent changes.
