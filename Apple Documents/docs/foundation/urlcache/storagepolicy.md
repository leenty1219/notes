---
title: "URLCache.StoragePolicy"
path: /documentation/foundation/urlcache/storagepolicy
url: https://developer.apple.com/documentation/foundation/urlcache/storagepolicy
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLCache.StoragePolicy

*Enumeration*

These constants specify the caching strategy used by an [`CachedURLResponse`](../cachedurlresponse.md) object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum StoragePolicy
```

## Topics

### Policies

- [`URLCache.StoragePolicy.allowed`](storagepolicy/allowed.md) — Storage in [`URLCache`](../urlcache.md) is allowed without restriction.
- [`URLCache.StoragePolicy.allowedInMemoryOnly`](storagepolicy/allowedinmemoryonly.md) — Storage in [`URLCache`](../urlcache.md) is allowed; however storage should be restricted to memory only.
- [`URLCache.StoragePolicy.notAllowed`](storagepolicy/notallowed.md) — Storage in [`URLCache`](../urlcache.md) is not allowed in any fashion, either in memory or on disk.

### Initializers

- [`init(rawValue:)`](storagepolicy/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
