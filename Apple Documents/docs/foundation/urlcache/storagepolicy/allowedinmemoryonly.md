---
title: "URLCache.StoragePolicy.allowedInMemoryOnly"
path: /documentation/foundation/urlcache/storagepolicy/allowedinmemoryonly
url: https://developer.apple.com/documentation/foundation/urlcache/storagepolicy/allowedinmemoryonly
kind: case
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLCache.StoragePolicy.allowedInMemoryOnly

*Case*

Storage in [`URLCache`](../../urlcache.md) is allowed; however storage should be restricted to memory only.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case allowedInMemoryOnly
```

## See Also

### Policies

- [`URLCache.StoragePolicy.allowed`](allowed.md) — Storage in [`URLCache`](../../urlcache.md) is allowed without restriction.
- [`URLCache.StoragePolicy.notAllowed`](notallowed.md) — Storage in [`URLCache`](../../urlcache.md) is not allowed in any fashion, either in memory or on disk.
