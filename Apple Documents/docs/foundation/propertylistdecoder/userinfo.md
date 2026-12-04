---
title: "userInfo"
path: /documentation/foundation/propertylistdecoder/userinfo
url: https://developer.apple.com/documentation/foundation/propertylistdecoder/userinfo
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# userInfo

*Instance Property*

A dictionary you use to customize decoding by providing contextual information.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@preconcurrency var userInfo: [CodingUserInfoKey : any Sendable] { get set }
```

## See Also

### Customizing Decoding

- [`decode(_:from:format:)`](decode(__from_format_)~ff7e4e.md) — Returns a value of the specified type by decoding a property list using the supplied format.
