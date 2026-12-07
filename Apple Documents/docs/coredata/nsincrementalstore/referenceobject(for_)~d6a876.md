---
title: "referenceObject(for:)"
path: /documentation/coredata/nsincrementalstore/referenceobject(for:)
url: https://developer.apple.com/documentation/coredata/nsincrementalstore/referenceobject(for:)
kind: method
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# referenceObject(for:)

*Instance Method*

Returns the reference data used to construct a given object ID.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func referenceObject(for objectID: NSManagedObjectID) -> Any
```

## Parameters

- `objectID`: An object ID created by the receiver.

## Return Value

The reference data used to construct objectID.

## Discussion

This method raises an [`invalidArgumentException`](../../foundation/nsexceptionname/invalidargumentexception.md) if the object ID was not created by the receiving store.

You should not override this method.

## See Also

### Manipulating Managed Objects

- [`execute(_:with:)`](execute(__with_)~60ab59.md) — Returns a value as appropriate for the given request, or nil if the request cannot be completed.
- [`newValuesForObject(with:with:)`](newvaluesforobject(with_with_)~35e684.md) — Returns an incremental store node encapsulating the persistent external values of the object with a given object ID.
- [`newValue(forRelationship:forObjectWith:with:)`](newvalue(forrelationship_forobjectwith_with_)~81bd4d.md) — Returns the relationship for the given relationship of the object with a given object ID.
- [`obtainPermanentIDs(for:)`](obtainpermanentids(for_)~8dca15.md) — Returns an array containing the object IDs for a given array of newly-inserted objects.
- [`newObjectID(for:referenceObject:)`](newobjectid(for_referenceobject_)~60f369.md) — Returns a new object ID that uses given data as the key.
