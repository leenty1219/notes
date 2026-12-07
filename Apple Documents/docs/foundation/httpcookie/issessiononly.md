---
title: "isSessionOnly"
path: /documentation/foundation/httpcookie/issessiononly
url: https://developer.apple.com/documentation/foundation/httpcookie/issessiononly
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isSessionOnly

*Instance Property*

A Boolean value that indicates whether the cookie should be discarded at the end of the session (regardless of expiration date).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isSessionOnly: Bool { get }
```

## Discussion

This value is [`true`](../../swift/true.md) if the cookie should be discarded at the end of the session (regardless of expiration date), otherwise [`false`](../../swift/false.md).

## See Also

### Determining cookie lifespan

- [`expiresDate`](expiresdate.md) — The cookie’s expiration date.
