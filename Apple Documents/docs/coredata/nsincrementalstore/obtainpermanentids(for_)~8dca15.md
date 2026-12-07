---
title: "obtainPermanentIDs(for:)"
path: /documentation/coredata/nsincrementalstore/obtainpermanentids(for:)
url: https://developer.apple.com/documentation/coredata/nsincrementalstore/obtainpermanentids(for:)
kind: method
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# obtainPermanentIDs(for:)

*Instance Method*

Returns an array containing the object IDs for a given array of newly-inserted objects.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func obtainPermanentIDs(for array: [NSManagedObject]) throws -> [NSManagedObjectID]
```

## Parameters

- `array`: An array of newly-inserted objects.

## Return Value

An array containing the object IDs for the objects in `array`.

## Discussion

The returned array must return the object IDs in the same order as the objects appear in `array`.

## Discussion

This method is called before [`execute(_:with:)`](execute(__with_)~60ab59.md) with a save request, to assign permanent IDs to newly-inserted objects.

## See Also

### Manipulating Managed Objects

- [`execute(_:with:)`](execute(__with_)~60ab59.md) — Returns a value as appropriate for the given request, or nil if the request cannot be completed.
- [`newValuesForObject(with:with:)`](newvaluesforobject(with_with_)~35e684.md) — Returns an incremental store node encapsulating the persistent external values of the object with a given object ID.
- [`newValue(forRelationship:forObjectWith:with:)`](newvalue(forrelationship_forobjectwith_with_)~81bd4d.md) — Returns the relationship for the given relationship of the object with a given object ID.
- [`newObjectID(for:referenceObject:)`](newobjectid(for_referenceobject_)~60f369.md) — Returns a new object ID that uses given data as the key.
- [`referenceObject(for:)`](referenceobject(for_)~d6a876.md) — Returns the reference data used to construct a given object ID.
