---
title: "path"
path: /documentation/foundation/httpcookie/path
url: https://developer.apple.com/documentation/foundation/httpcookie/path
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# path

*Instance Property*

The cookie’s path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var path: String { get }
```

## Discussion

The cookie will be sent with requests for this path in the cookie’s domain, and all paths that have this prefix. A path of `"/"` means the cookie will be sent for all URLs in the domain.

## See Also

### Getting cookie host properties

- [`domain`](domain.md) — The domain of the cookie.
- [`portList`](portlist.md) — The cookie’s port list.
