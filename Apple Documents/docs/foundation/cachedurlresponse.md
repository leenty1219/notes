---
title: "CachedURLResponse"
path: /documentation/foundation/cachedurlresponse
url: https://developer.apple.com/documentation/foundation/cachedurlresponse
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CachedURLResponse

*Class*

A cached response to a URL request.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class CachedURLResponse
```

## Mentioned in

- [Accessing cached data](accessing-cached-data.md)

## Overview

A [`CachedURLResponse`](cachedurlresponse.md) object provides the server’s response metadata in the form of a [`URLResponse`](urlresponse.md) object, along with an [NSData](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/PropertyLists/OldStylePlists/OldStylePLists.html#//apple_ref/doc/uid/20001012-47169) object containing the actual cached content data. Its storage policy determines whether the response should be cached on disk, in memory, or not at all.

Cached responses also contain a user info dictionary where you can store app-specific information about the cached item.

The [`URLCache`](urlcache.md) class stores and retrieves instances of [`CachedURLResponse`](cachedurlresponse.md).

## Topics

### Creating a cached URL response

- [`init(response:data:)`](cachedurlresponse/init(response_data_)~55d9c5.md) — Creates a cached URL response instance.
- [`init(response:data:userInfo:storagePolicy:)`](cachedurlresponse/init(response_data_userinfo_storagepolicy_)~a492d5.md) — Creates a cached URL response with a given server response, data, user-info dictionary, and storage policy.

### Getting cached URL response properties

- [`data`](cachedurlresponse/data.md) — The cached response’s data.
- [`response`](cachedurlresponse/response.md) — The URL response object associated with the instance.
- [`storagePolicy`](cachedurlresponse/storagepolicy.md) — The cached response’s storage policy.
- [`userInfo`](cachedurlresponse/userinfo.md) — The cached response’s user info dictionary.

### Setting cache storage policies

- [`URLCache.StoragePolicy`](urlcache/storagepolicy.md) — These constants specify the caching strategy used by an [`CachedURLResponse`](cachedurlresponse.md) object.

### Initializers

- [`init(coder:)`](cachedurlresponse/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Cache behavior

- [Accessing cached data](accessing-cached-data.md) — Control how URL requests make use of previously cached data.
- [`URLCache`](urlcache.md) — An object that maps URL requests to cached response objects.
