---
title: "userInfo"
path: /documentation/foundation/cachedurlresponse/userinfo
url: https://developer.apple.com/documentation/foundation/cachedurlresponse/userinfo
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# userInfo

*Instance Property*

The cached response’s user info dictionary.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var userInfo: [AnyHashable : Any]? { get }
```

## Mentioned in

- [Accessing cached data](../accessing-cached-data.md)

## Discussion

This value is `nil` if there is no user info dictionary.

## See Also

### Getting cached URL response properties

- [`data`](data.md) — The cached response’s data.
- [`response`](response.md) — The URL response object associated with the instance.
- [`storagePolicy`](storagepolicy.md) — The cached response’s storage policy.
