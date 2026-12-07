---
title: "userInfo"
path: /documentation/foundation/propertylistencoder/userinfo
url: https://developer.apple.com/documentation/foundation/propertylistencoder/userinfo
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# userInfo

*Instance Property*

A dictionary you use to customize the encoding process by providing contextual information.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@preconcurrency var userInfo: [CodingUserInfoKey : any Sendable] { get set }
```

## See Also

### Customizing Encoding

- [`outputFormat`](outputformat.md) — A value that determines which property list format is used during encoding.
