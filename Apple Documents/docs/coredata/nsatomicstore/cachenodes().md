---
title: "cacheNodes()"
path: /documentation/coredata/nsatomicstore/cachenodes()
url: https://developer.apple.com/documentation/coredata/nsatomicstore/cachenodes()
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# cacheNodes()

*Instance Method*

Returns the set of cache nodes registered with the receiver.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func cacheNodes() -> Set<NSAtomicStoreCacheNode>
```

## Return Value

The set of cache nodes registered with the receiver.

## Discussion

You should modify this collection using [`addCacheNodes(_:)`](addcachenodes(__)~dd711e.md): and [`willRemoveCacheNodes(_:)`](willremovecachenodes(__)~512781.md).

## See Also

### Utility Methods

- [`cacheNode(for:)`](cachenode(for_)~72c837.md) — Returns the cache node for a given managed object ID.
- [`referenceObject(for:)`](referenceobject(for_)~d6a876.md) — Returns the reference object for a given managed object ID.
