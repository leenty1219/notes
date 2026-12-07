---
title: "init(memoryCapacity:diskCapacity:directory:)"
path: /documentation/foundation/urlcache/init(memorycapacity:diskcapacity:directory:)
url: https://developer.apple.com/documentation/foundation/urlcache/init(memorycapacity:diskcapacity:directory:)
kind: init
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(memoryCapacity:diskCapacity:directory:)

*Initializer*

Creates a URL cache object with the specified memory and disk capacities, in the specified directory.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
convenience init(memoryCapacity: Int, diskCapacity: Int, directory: URL? = nil)
```

## Parameters

- `memoryCapacity`: The memory capacity of the cache, in bytes.
- `diskCapacity`: The disk capacity of the cache, in bytes.
- `directory`: The path to an on-disk directory, where the system stores the on-disk cache. If `directory` is `nil`, the cache uses a default directory.

## Discussion

A disk cache measured in the tens of megabytes is acceptable in most cases.

## See Also

### Creating a new cache object

- [`init(memoryCapacity:diskCapacity:diskPath:)`](init(memorycapacity_diskcapacity_diskpath_)~c7c1b7.md) — Creates a URL cache object with the specified values. *(deprecated)*
