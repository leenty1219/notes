---
title: "addCacheNodes(_:)"
path: /documentation/coredata/nsatomicstore/addcachenodes(_:)
url: https://developer.apple.com/documentation/coredata/nsatomicstore/addcachenodes(_:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# addCacheNodes(_:)

*Instance Method*

Registers a set of cache nodes with the receiver.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func addCacheNodes(_ cacheNodes: Set<NSAtomicStoreCacheNode>)
```

## Parameters

- `cacheNodes`: A set of cache nodes.

## Discussion

You should invoke this method in a subclass during the call to [`load()`](load().md) to register the loaded information with the store.

## See Also

### Loading a Store

- [`load()`](load().md) — Loads the cache nodes for the receiver.
- [`objectID(for:withReferenceObject:)`](objectid(for_withreferenceobject_)~497d36.md) — Returns a managed object ID from the reference data for a specified entity.
