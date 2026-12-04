---
title: "init(memoryCapacity:diskCapacity:diskPath:)"
path: /documentation/foundation/urlcache/init(memorycapacity:diskcapacity:diskpath:)
url: https://developer.apple.com/documentation/foundation/urlcache/init(memorycapacity:diskcapacity:diskpath:)
kind: init
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# init(memoryCapacity:diskCapacity:diskPath:)

*Initializer*

Creates a URL cache object with the specified values.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.2+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
init(memoryCapacity: Int, diskCapacity: Int, diskPath path: String?)
```

## Parameters

- `memoryCapacity`: The memory capacity of the cache, in bytes.
- `diskCapacity`: The disk capacity of the cache, in bytes.
- `path`: In macOS, `path` is the location at which to store the on-disk cache.

  In iOS, `path` is the name of a subdirectory of the application’s default cache directory in which to store the on-disk cache (the subdirectory is created if it does not exist).

## Return Value

The initialized cache object.

## Discussion

The returned cache instance is backed by disk, so you have more leeway when choosing the capacity for this kind of cache. A disk cache measured in the tens of megabytes should be acceptable in most cases.

## See Also

### Related Documentation

- [`shared`](shared.md) — The shared URL cache instance.

### Creating a new cache object

- [`init(memoryCapacity:diskCapacity:directory:)`](init(memorycapacity_diskcapacity_directory_)~d08540.md) — Creates a URL cache object with the specified memory and disk capacities, in the specified directory.
