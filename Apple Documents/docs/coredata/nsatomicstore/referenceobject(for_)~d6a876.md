---
title: "referenceObject(for:)"
path: /documentation/coredata/nsatomicstore/referenceobject(for:)
url: https://developer.apple.com/documentation/coredata/nsatomicstore/referenceobject(for:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# referenceObject(for:)

*Instance Method*

Returns the reference object for a given managed object ID.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func referenceObject(for objectID: NSManagedObjectID) -> Any
```

## Parameters

- `objectID`: A managed object ID.

## Return Value

The reference object for `objectID`.

## Discussion

Subclasses should invoke this method to extract the reference data from the object ID for each cache node if the data is to be made persistent.

## See Also

### Utility Methods

- [`cacheNodes()`](cachenodes().md) — Returns the set of cache nodes registered with the receiver.
- [`cacheNode(for:)`](cachenode(for_)~72c837.md) — Returns the cache node for a given managed object ID.
