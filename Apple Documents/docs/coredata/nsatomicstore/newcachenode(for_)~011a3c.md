---
title: "newCacheNode(for:)"
path: /documentation/coredata/nsatomicstore/newcachenode(for:)
url: https://developer.apple.com/documentation/coredata/nsatomicstore/newcachenode(for:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# newCacheNode(for:)

*Instance Method*

Returns a new cache node for a given managed object.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func newCacheNode(for managedObject: NSManagedObject) -> NSAtomicStoreCacheNode
```

## Parameters

- `managedObject`: A managed object.

## Return Value

A new cache node for `managedObject`.

## Discussion

This method is invoked by the framework during a save operation, once for each newly-inserted managed object. It should pull information from the managed object and return a cache node containing the information (the node will be registered by the framework).

### Special Considerations

You must override this method.

## See Also

### Updating Cache Nodes

- [`newReferenceObject(for:)`](newreferenceobject(for_)~639532.md) — Returns a new reference object for a given managed object.
- [`updateCacheNode(_:from:)`](updatecachenode(__from_)~62998a.md) — Updates the given cache node using the values in a given managed object.
- [`willRemoveCacheNodes(_:)`](willremovecachenodes(__)~512781.md) — Method invoked before the store removes the given collection of cache nodes.
