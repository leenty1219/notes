---
title: "updateCacheNode(_:from:)"
path: /documentation/coredata/nsatomicstore/updatecachenode(_:from:)
url: https://developer.apple.com/documentation/coredata/nsatomicstore/updatecachenode(_:from:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# updateCacheNode(_:from:)

*Instance Method*

Updates the given cache node using the values in a given managed object.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func updateCacheNode(_ node: NSAtomicStoreCacheNode, from managedObject: NSManagedObject)
```

## Parameters

- `node`: The cache node to update.
- `managedObject`: The managed object with which to update `node`.

## Discussion

This method is invoked by the framework after a save operation on a managed object context, once for each updated `NSManagedObject` instance.

You override this method in a subclass to take the information from `managedObject` and update `node`.

### Special Considerations

You must override this method.

## See Also

### Updating Cache Nodes

- [`newCacheNode(for:)`](newcachenode(for_)~011a3c.md) — Returns a new cache node for a given managed object.
- [`newReferenceObject(for:)`](newreferenceobject(for_)~639532.md) — Returns a new reference object for a given managed object.
- [`willRemoveCacheNodes(_:)`](willremovecachenodes(__)~512781.md) — Method invoked before the store removes the given collection of cache nodes.
