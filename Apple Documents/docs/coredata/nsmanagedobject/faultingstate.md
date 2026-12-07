---
title: "faultingState"
path: /documentation/coredata/nsmanagedobject/faultingstate
url: https://developer.apple.com/documentation/coredata/nsmanagedobject/faultingstate
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# faultingState

*Instance Property*

The faulting state of the managed object.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var faultingState: Int { get }
```

## Return Value

`0` if the object is fully initialized as a managed object and not transitioning to or from another state, otherwise some other value.

## Discussion

`0` if the object is fully initialized as a managed object and not transitioning to or from another state, otherwise some other value. This property allows you to determine if an object is in a transitional phase when receiving a key-value observing change notification.

## See Also

### Getting State Information

- [`managedObjectContext`](managedobjectcontext.md) — The managed object context with which the managed object is registered.
- [`hasChanges`](haschanges.md) — A Boolean value that indicates whether the managed object has been inserted, has been deleted, or has unsaved changes.
- [`isInserted`](isinserted.md) — A Boolean value that indicates whether the managed object has been inserted in a managed object context.
- [`isUpdated`](isupdated.md) — A Boolean value that indicates whether the managed object has unsaved changes.
- [`isDeleted`](isdeleted.md) — A Boolean value that indicates whether the managed object will be deleted during the next save.
- [`isFault`](isfault.md) — A Boolean value that indicates whether the managed object is a fault.
- [`hasFault(forRelationshipNamed:)`](hasfault(forrelationshipnamed_)~a88c43.md) — Returns a Boolean value that indicates whether the relationship for a given key is a fault.
- [`hasPersistentChangedValues`](haspersistentchangedvalues.md) — A Boolean value that indicates whether the managed object has persistent changes.
