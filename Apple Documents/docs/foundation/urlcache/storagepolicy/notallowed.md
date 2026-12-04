---
title: "URLCache.StoragePolicy.notAllowed"
path: /documentation/foundation/urlcache/storagepolicy/notallowed
url: https://developer.apple.com/documentation/foundation/urlcache/storagepolicy/notallowed
kind: case
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLCache.StoragePolicy.notAllowed

*Case*

Storage in [`URLCache`](../../urlcache.md) is not allowed in any fashion, either in memory or on disk.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case notAllowed
```

## See Also

### Policies

- [`URLCache.StoragePolicy.allowed`](allowed.md) — Storage in [`URLCache`](../../urlcache.md) is allowed without restriction.
- [`URLCache.StoragePolicy.allowedInMemoryOnly`](allowedinmemoryonly.md) — Storage in [`URLCache`](../../urlcache.md) is allowed; however storage should be restricted to memory only.
