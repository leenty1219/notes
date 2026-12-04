---
title: "version"
path: /documentation/foundation/httpcookie/version
url: https://developer.apple.com/documentation/foundation/httpcookie/version
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# version

*Instance Property*

The cookie’s version.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var version: Int { get }
```

## Discussion

Version 0 maps to “old-style” Netscape cookies. Version 1 maps to [RFC 6265](https://tools.ietf.org/html/rfc6265) cookies.

## See Also

### Getting cookie metadata

- [`name`](name.md) — The cookie’s name.
- [`value`](value.md) — The cookie’s string value.
