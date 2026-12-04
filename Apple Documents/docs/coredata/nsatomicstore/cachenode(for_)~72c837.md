---
title: "cacheNode(for:)"
path: /documentation/coredata/nsatomicstore/cachenode(for:)
url: https://developer.apple.com/documentation/coredata/nsatomicstore/cachenode(for:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# cacheNode(for:)

*Instance Method*

Returns the cache node for a given managed object ID.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func cacheNode(for objectID: NSManagedObjectID) -> NSAtomicStoreCacheNode?
```

## Parameters

- `objectID`: A managed object ID.

## Return Value

The cache node for `objectID`.

## Discussion

This method is normally used by cache nodes to locate related cache nodes (by relationships).

## See Also

### Utility Methods

- [`cacheNodes()`](cachenodes().md) — Returns the set of cache nodes registered with the receiver.
- [`referenceObject(for:)`](referenceobject(for_)~d6a876.md) — Returns the reference object for a given managed object ID.
