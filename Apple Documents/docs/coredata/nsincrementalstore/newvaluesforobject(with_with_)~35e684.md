---
title: "newValuesForObject(with:with:)"
path: /documentation/coredata/nsincrementalstore/newvaluesforobject(with:with:)
url: https://developer.apple.com/documentation/coredata/nsincrementalstore/newvaluesforobject(with:with:)
kind: method
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# newValuesForObject(with:with:)

*Instance Method*

Returns an incremental store node encapsulating the persistent external values of the object with a given object ID.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func newValuesForObject(with objectID: NSManagedObjectID, with context: NSManagedObjectContext) throws -> NSIncrementalStoreNode
```

## Parameters

- `objectID`: The ID of the object for which values are requested.
- `context`: The managed object context into which values will be returned.

## Return Value

An incremental store node encapsulating the persistent external values of the object with object ID `objectID`, or `nil` if the corresponding object cannot be found.

## Discussion

The returned node should include all attributes values and may include to-one relationship values as instances of [`NSManagedObjectID`](../nsmanagedobjectid.md).

If an object with object ID `objectID` cannot be found, the method should return `nil` and—if `error` is not `NULL`—create and return an appropriate error object in `error`.

## See Also

### Manipulating Managed Objects

- [`execute(_:with:)`](execute(__with_)~60ab59.md) — Returns a value as appropriate for the given request, or nil if the request cannot be completed.
- [`newValue(forRelationship:forObjectWith:with:)`](newvalue(forrelationship_forobjectwith_with_)~81bd4d.md) — Returns the relationship for the given relationship of the object with a given object ID.
- [`obtainPermanentIDs(for:)`](obtainpermanentids(for_)~8dca15.md) — Returns an array containing the object IDs for a given array of newly-inserted objects.
- [`newObjectID(for:referenceObject:)`](newobjectid(for_referenceobject_)~60f369.md) — Returns a new object ID that uses given data as the key.
- [`referenceObject(for:)`](referenceobject(for_)~d6a876.md) — Returns the reference data used to construct a given object ID.
