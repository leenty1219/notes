---
title: "objectID(for:withReferenceObject:)"
path: /documentation/coredata/nsatomicstore/objectid(for:withreferenceobject:)
url: https://developer.apple.com/documentation/coredata/nsatomicstore/objectid(for:withreferenceobject:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# objectID(for:withReferenceObject:)

*Instance Method*

Returns a managed object ID from the reference data for a specified entity.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func objectID(for entity: NSEntityDescription, withReferenceObject data: Any) -> NSManagedObjectID
```

## Parameters

- `entity`: An entity description object.
- `data`: Reference data for which the managed object ID is required.

## Return Value

The managed object ID from the reference data for a specified entity

## Discussion

You use this method to create managed object IDs which are then used to create cache nodes for information being loaded into the store.

### Special Considerations

You should not override this method.

## See Also

### Loading a Store

- [`load()`](load().md) — Loads the cache nodes for the receiver.
- [`addCacheNodes(_:)`](addcachenodes(__)~dd711e.md) — Registers a set of cache nodes with the receiver.
