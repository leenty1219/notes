---
title: "init(rawValue:)"
path: /documentation/foundation/httpcookiestringpolicy/init(rawvalue:)
url: https://developer.apple.com/documentation/foundation/httpcookiestringpolicy/init(rawvalue:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(rawValue:)

*Initializer*

Creates an HTTP cookie string policy from the given raw string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(rawValue: String)
```

## Discussion

URL Loading System ignores any policy with a raw value other than the predefined policy values: `strict` and `lax`.
