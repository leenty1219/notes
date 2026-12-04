---
title: "newObjectID(for:referenceObject:)"
path: /documentation/coredata/nsincrementalstore/newobjectid(for:referenceobject:)
url: https://developer.apple.com/documentation/coredata/nsincrementalstore/newobjectid(for:referenceobject:)
kind: method
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# newObjectID(for:referenceObject:)

*Instance Method*

Returns a new object ID that uses given data as the key.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func newObjectID(for entity: NSEntityDescription, referenceObject data: Any) -> NSManagedObjectID
```

## Parameters

- `entity`: The entity for the new object ID.
- `data`: An object of type [`NSString`](../../foundation/nsstring.md) or [`NSNumber`](../../foundation/nsnumber.md) to use as the key.

## Return Value

A new object ID for an instance of the entity specified by `entity` and that uses `data` as the key.

## Discussion

You should not override this method.

## See Also

### Manipulating Managed Objects

- [`execute(_:with:)`](execute(__with_)~60ab59.md) — Returns a value as appropriate for the given request, or nil if the request cannot be completed.
- [`newValuesForObject(with:with:)`](newvaluesforobject(with_with_)~35e684.md) — Returns an incremental store node encapsulating the persistent external values of the object with a given object ID.
- [`newValue(forRelationship:forObjectWith:with:)`](newvalue(forrelationship_forobjectwith_with_)~81bd4d.md) — Returns the relationship for the given relationship of the object with a given object ID.
- [`obtainPermanentIDs(for:)`](obtainpermanentids(for_)~8dca15.md) — Returns an array containing the object IDs for a given array of newly-inserted objects.
- [`referenceObject(for:)`](referenceobject(for_)~d6a876.md) — Returns the reference data used to construct a given object ID.
