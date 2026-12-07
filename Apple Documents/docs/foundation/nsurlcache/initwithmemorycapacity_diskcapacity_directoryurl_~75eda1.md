---
title: "initWithMemoryCapacity:diskCapacity:directoryURL:"
path: /documentation/foundation/nsurlcache/initwithmemorycapacity:diskcapacity:directoryurl:
url: https://developer.apple.com/documentation/foundation/nsurlcache/initwithmemorycapacity:diskcapacity:directoryurl:
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# initWithMemoryCapacity:diskCapacity:directoryURL:

*Instance Method*

Creates a URL cache object with the specified memory and disk capacities, in the specified directory.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```occ
- (instancetype) initWithMemoryCapacity:(NSUInteger) memoryCapacity diskCapacity:(NSUInteger) diskCapacity directoryURL:(NSURL *) directoryURL;
```

## Parameters

- `memoryCapacity`: The memory capacity of the cache, in bytes.
- `diskCapacity`: The disk capacity of the cache, in bytes.
- `directoryURL`: The path to an on-disk directory at which to store the on-disk cache. If `directory` is `nil`, the cache uses a default directory.

## Discussion

A disk cache measured in the tens of megabytes should be acceptable in most cases.

## See Also

### Creating a new cache object

- [`init(memoryCapacity:diskCapacity:diskPath:)`](../urlcache/init(memorycapacity_diskcapacity_diskpath_)~c7c1b7.md) — Creates a URL cache object with the specified values. *(deprecated)*
