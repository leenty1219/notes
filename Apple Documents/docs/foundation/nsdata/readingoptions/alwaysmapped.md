---
title: "alwaysMapped"
path: /documentation/foundation/nsdata/readingoptions/alwaysmapped
url: https://developer.apple.com/documentation/foundation/nsdata/readingoptions/alwaysmapped
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# alwaysMapped

*Type Property*

Hint to map the file in if possible.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var alwaysMapped: NSData.ReadingOptions { get }
```

## Discussion

This takes precedence over [`mappedIfSafe`](mappedifsafe.md) if both are given.

## See Also

### Constants

- [`mappedIfSafe`](mappedifsafe.md) — A hint indicating the file should be mapped into virtual memory, if possible and safe.
- [`uncached`](uncached.md) — A hint indicating the file should not be stored in the file-system caches.
