---
title: "mappedIfSafe"
path: /documentation/foundation/nsdata/readingoptions/mappedifsafe
url: https://developer.apple.com/documentation/foundation/nsdata/readingoptions/mappedifsafe
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# mappedIfSafe

*Type Property*

A hint indicating the file should be mapped into virtual memory, if possible and safe.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var mappedIfSafe: NSData.ReadingOptions { get }
```

## See Also

### Constants

- [`uncached`](uncached.md) — A hint indicating the file should not be stored in the file-system caches.
- [`alwaysMapped`](alwaysmapped.md) — Hint to map the file in if possible.
