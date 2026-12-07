---
title: "URLCache"
path: /documentation/foundation/urlcache
url: https://developer.apple.com/documentation/foundation/urlcache
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLCache

*Class*

An object that maps URL requests to cached response objects.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class URLCache
```

## Mentioned in

- [Accessing cached data](accessing-cached-data.md)

## Overview

The [`URLCache`](urlcache.md) class implements the caching of responses to URL load requests, by mapping [`NSURLRequest`](nsurlrequest.md) objects to [`CachedURLResponse`](cachedurlresponse.md) objects. It provides a composite in-memory and on-disk cache, and lets you manipulate the sizes of both the in-memory and on-disk portions. You can also control the path where cache data is persistently stored.

> **Note**
>
>  In iOS, the on-disk cache may be purged when the system runs low on disk space, but only when your app is not running.

### Thread safety

In iOS 8 and later, and macOS 10.10 and later, [`URLCache`](urlcache.md) is thread safe.

Although [`URLCache`](urlcache.md) instance methods can safely be called from multiple execution contexts at the same time, be aware that methods like  [`cachedResponse(for:)`](urlcache/cachedresponse(for_)~cef68a.md) and [`storeCachedResponse(_:for:)`](urlcache/storecachedresponse(__for_)-7p7bl~d5ba25.md) have an unavoidable race condition when attempting to read or write responses for the same request.

Subclasses of [`URLCache`](urlcache.md) must implement overridden methods in such a thread-safe manner.

### Subclassing notes

The [`URLCache`](urlcache.md) class is meant to be used as-is, but you can subclass it when you have specific needs. For example, you might want to screen which responses are cached, or reimplement the storage mechanism for security or other reasons.

When overriding methods of this class, be aware that methods that take a `task` parameter are preferred by the system to those that do not. Therefore, you should override the task-based methods when subclassing, as follows:

- Storing responses in the cache — Override the task-based [`storeCachedResponse(_:for:)`](urlcache/storecachedresponse(__for_)-8uq91~1e8936.md), instead of or in addition to the request-based [`storeCachedResponse(_:for:)`](urlcache/storecachedresponse(__for_)-7p7bl~d5ba25.md).
- Getting responses from the cache — Override [`getCachedResponse(for:completionHandler:)`](urlcache/getcachedresponse(for_completionhandler_)~370a6c.md), instead of or in addition to [`cachedResponse(for:)`](urlcache/cachedresponse(for_)~cef68a.md).
- Removing cached responses — Override the task-based [`removeCachedResponse(for:)`](urlcache/removecachedresponse(for_)-1zwp6~20f864.md), instead of or in addition to the request-based [`removeCachedResponse(for:)`](urlcache/removecachedresponse(for_)-1dh89~c0b6c2.md).

## Topics

### Getting and setting shared cache

- [`shared`](urlcache/shared.md) — The shared URL cache instance.

### Creating a new cache object

- [`init(memoryCapacity:diskCapacity:directory:)`](urlcache/init(memorycapacity_diskcapacity_directory_)~d08540.md) — Creates a URL cache object with the specified memory and disk capacities, in the specified directory.
- [`init(memoryCapacity:diskCapacity:diskPath:)`](urlcache/init(memorycapacity_diskcapacity_diskpath_)~c7c1b7.md) — Creates a URL cache object with the specified values. *(deprecated)*

### Getting and storing cached objects

- [`cachedResponse(for:)`](urlcache/cachedresponse(for_)~cef68a.md) — Returns the cached URL response in the cache for the specified URL request.
- [`storeCachedResponse(_:for:)`](urlcache/storecachedresponse(__for_)-7p7bl~d5ba25.md) — Stores a cached URL response for a specified request.
- [`getCachedResponse(for:completionHandler:)`](urlcache/getcachedresponse(for_completionhandler_)~370a6c.md) — Gets the cached URL response for a data task, passing it to the provided completion handler.
- [`storeCachedResponse(_:for:)`](urlcache/storecachedresponse(__for_)-8uq91~1e8936.md) — Stores a cached URL response for a specified data task.

### Removing cached objects

- [`removeCachedResponse(for:)`](urlcache/removecachedresponse(for_)-1dh89~c0b6c2.md) — Removes the cached URL response for a specified URL request.
- [`removeCachedResponse(for:)`](urlcache/removecachedresponse(for_)-1zwp6~20f864.md) — Removes the cached URL response for a specified data task.
- [`removeCachedResponses(since:)`](urlcache/removecachedresponses(since_)~35cee9.md) — Clears the given cache of any cached responses since the provided date.
- [`removeAllCachedResponses()`](urlcache/removeallcachedresponses().md) — Clears the receiver’s cache, removing all stored cached URL responses.

### Getting and setting on-disk cache properties

- [`currentDiskUsage`](urlcache/currentdiskusage.md) — The current size of the on-disk cache, in bytes.
- [`diskCapacity`](urlcache/diskcapacity.md) — The capacity of the on-disk cache, in bytes.

### Getting and setting in-memory cache properties

- [`currentMemoryUsage`](urlcache/currentmemoryusage.md) — The current size of the in-memory cache, in bytes.
- [`memoryCapacity`](urlcache/memorycapacity.md) — The capacity of the in-memory cache, in bytes.

### Cache storage policies

- [`URLCache.StoragePolicy`](urlcache/storagepolicy.md) — These constants specify the caching strategy used by an [`CachedURLResponse`](cachedurlresponse.md) object.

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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Cache behavior

- [Accessing cached data](accessing-cached-data.md) — Control how URL requests make use of previously cached data.
- [`CachedURLResponse`](cachedurlresponse.md) — A cached response to a URL request.
