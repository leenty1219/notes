---
title: "hasFault(forRelationshipNamed:)"
path: /documentation/coredata/nsmanagedobject/hasfault(forrelationshipnamed:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobject/hasfault(forrelationshipnamed:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# hasFault(forRelationshipNamed:)

*Instance Method*

Returns a Boolean value that indicates whether the relationship for a given key is a fault.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func hasFault(forRelationshipNamed key: String) -> Bool
```

## Parameters

- `key`: The name of one of the receiver’s relationships.

## Return Value

[`true`](../../swift/true.md) if the relationship for `key` is a fault; otherwise, [`false`](../../swift/false.md).

## Discussion

If the specified relationship is a fault, calling this method does not result in the fault firing.

## See Also

### Getting State Information

- [`managedObjectContext`](managedobjectcontext.md) — The managed object context with which the managed object is registered.
- [`hasChanges`](haschanges.md) — A Boolean value that indicates whether the managed object has been inserted, has been deleted, or has unsaved changes.
- [`isInserted`](isinserted.md) — A Boolean value that indicates whether the managed object has been inserted in a managed object context.
- [`isUpdated`](isupdated.md) — A Boolean value that indicates whether the managed object has unsaved changes.
- [`isDeleted`](isdeleted.md) — A Boolean value that indicates whether the managed object will be deleted during the next save.
- [`isFault`](isfault.md) — A Boolean value that indicates whether the managed object is a fault.
- [`faultingState`](faultingstate.md) — The faulting state of the managed object.
- [`hasPersistentChangedValues`](haspersistentchangedvalues.md) — A Boolean value that indicates whether the managed object has persistent changes.
