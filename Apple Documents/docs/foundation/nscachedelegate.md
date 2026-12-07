---
title: "NSCacheDelegate"
path: /documentation/foundation/nscachedelegate
url: https://developer.apple.com/documentation/foundation/nscachedelegate
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSCacheDelegate

*Protocol*

The delegate of an [`NSCache`](nscache.md) object implements this protocol to perform specialized actions when an object is about to be evicted or removed from the cache.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol NSCacheDelegate : NSObjectProtocol
```

## Topics

### Responding to Object Eviction

- [`cache(_:willEvictObject:)`](nscachedelegate/cache(__willevictobject_)~13f839.md) — Called when an object is about to be evicted or removed from the cache.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Managing the Delegate

- [`delegate`](nscache/delegate.md) — The cache’s delegate.
