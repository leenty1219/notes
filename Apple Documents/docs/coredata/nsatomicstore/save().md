---
title: "save()"
path: /documentation/coredata/nsatomicstore/save()
url: https://developer.apple.com/documentation/coredata/nsatomicstore/save()
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# save()

*Instance Method*

Saves the cache nodes.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func save() throws
```

## Discussion

You override this method to make persistent the necessary information from the cache nodes to the URL specified for the receiver.

### Special Considerations

You must override this method.

## See Also

### Related Documentation

- [`updateCacheNode(_:from:)`](updatecachenode(__from_)~62998a.md) — Updates the given cache node using the values in a given managed object.
- [`willRemoveCacheNodes(_:)`](willremovecachenodes(__)~512781.md) — Method invoked before the store removes the given collection of cache nodes.
- [`newReferenceObject(for:)`](newreferenceobject(for_)~639532.md) — Returns a new reference object for a given managed object.
