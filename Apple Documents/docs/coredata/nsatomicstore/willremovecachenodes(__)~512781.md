---
title: "willRemoveCacheNodes(_:)"
path: /documentation/coredata/nsatomicstore/willremovecachenodes(_:)
url: https://developer.apple.com/documentation/coredata/nsatomicstore/willremovecachenodes(_:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# willRemoveCacheNodes(_:)

*Instance Method*

Method invoked before the store removes the given collection of cache nodes.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func willRemoveCacheNodes(_ cacheNodes: Set<NSAtomicStoreCacheNode>)
```

## Parameters

- `cacheNodes`: The set of cache nodes to remove.

## Discussion

This method is invoked by the store before the call to [`save()`](save().md) with the collection of cache nodes marked as deleted by a managed object context.  You can override this method to track the nodes which will not be made persistent in the [`save()`](save().md) method.

You should not invoke this method directly in a subclass.

## See Also

### Related Documentation

- [`save()`](save().md) — Saves the cache nodes.

### Updating Cache Nodes

- [`newCacheNode(for:)`](newcachenode(for_)~011a3c.md) — Returns a new cache node for a given managed object.
- [`newReferenceObject(for:)`](newreferenceobject(for_)~639532.md) — Returns a new reference object for a given managed object.
- [`updateCacheNode(_:from:)`](updatecachenode(__from_)~62998a.md) — Updates the given cache node using the values in a given managed object.
