---
title: "NSCache"
path: /documentation/foundation/nscache
url: https://developer.apple.com/documentation/foundation/nscache
kind: class
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSCache

*Class*

A mutable collection you use to temporarily store transient key-value pairs that are subject to eviction when resources are low.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSCache<KeyType, ObjectType> where KeyType : AnyObject, ObjectType : AnyObject
```

## Overview

Cache objects differ from other mutable collections in a few ways:

- The [`NSCache`](nscache.md) class incorporates various auto-eviction policies, which ensure that a cache doesn’t use too much of the system’s memory. If memory is needed by other applications, these policies remove some items from the cache, minimizing its memory footprint.
- You can add, remove, and query items in the cache from different threads without having to lock the cache yourself.
- Unlike an [`NSMutableDictionary`](nsmutabledictionary.md) object, a cache does not copy the key objects that are put into it.

You typically use [`NSCache`](nscache.md) objects to temporarily store objects with transient data that are expensive to create. Reusing these objects can provide performance benefits, because their values do not have to be recalculated. However, the objects are not critical to the application and can be discarded if memory is tight. If discarded, their values will have to be recomputed again when needed.

Objects that have subcomponents that can be discarded when not being used can adopt the [`NSDiscardableContent`](nsdiscardablecontent.md) protocol to improve cache eviction behavior. By default, [`NSDiscardableContent`](nsdiscardablecontent.md) objects in a cache are automatically removed if their content is discarded, although this automatic removal policy can be changed. If an [`NSDiscardableContent`](nsdiscardablecontent.md) object is put into the cache, the cache calls [`discardContentIfPossible()`](nsdiscardablecontent/discardcontentifpossible().md) on it upon its removal.

## Topics

### Managing the Name

- [`name`](nscache/name.md) — The name of the cache.

### Managing Cache Size

- [`countLimit`](nscache/countlimit.md) — The maximum number of objects the cache should hold.
- [`totalCostLimit`](nscache/totalcostlimit.md) — The maximum total cost that the cache can hold before it starts evicting objects.

### Managing Discardable Content

- [`evictsObjectsWithDiscardedContent`](nscache/evictsobjectswithdiscardedcontent.md) — Whether the cache will automatically evict discardable-content objects whose content has been discarded.
- [`NSDiscardableContent`](nsdiscardablecontent.md) — You implement this protocol when a class’s objects have subcomponents that can be discarded when not being used, thereby giving an application a smaller memory footprint.

### Managing the Delegate

- [`delegate`](nscache/delegate.md) — The cache’s delegate.
- [`NSCacheDelegate`](nscachedelegate.md) — The delegate of an [`NSCache`](nscache.md) object implements this protocol to perform specialized actions when an object is about to be evicted or removed from the cache.

### Getting a Cached Value

- [`object(forKey:)`](nscache/object(forkey_)~d522e8.md) — Returns the value associated with a given key.

### Adding and Removing Cached Values

- [`setObject(_:forKey:)`](nscache/setobject(__forkey_)~4e79f7.md) — Sets the value of the specified key in the cache.
- [`setObject(_:forKey:cost:)`](nscache/setobject(__forkey_cost_)~48b7ae.md) — Sets the value of the specified key in the cache, and associates the key-value pair with the specified cost.
- [`removeObject(forKey:)`](nscache/removeobject(forkey_)~26fb62.md) — Removes the value of the specified key in the cache.
- [`removeAllObjects()`](nscache/removeallobjects().md) — Empties the cache.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Purgeable Collections

- [`NSPurgeableData`](nspurgeabledata.md) — A mutable data object containing bytes that can be discarded when they’re no longer needed.
