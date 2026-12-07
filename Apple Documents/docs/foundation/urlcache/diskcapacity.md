---
title: "diskCapacity"
path: /documentation/foundation/urlcache/diskcapacity
url: https://developer.apple.com/documentation/foundation/urlcache/diskcapacity
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# diskCapacity

*Instance Property*

The capacity of the on-disk cache, in bytes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var diskCapacity: Int { get set }
```

## Mentioned in

- [Accessing cached data](../accessing-cached-data.md)

## Discussion

When set, the on-disk cache will truncate its contents to the given size, if necessary.

## See Also

### Getting and setting on-disk cache properties

- [`currentDiskUsage`](currentdiskusage.md) — The current size of the on-disk cache, in bytes.
