---
title: "sameSitePolicy"
path: /documentation/foundation/httpcookie/samesitepolicy
url: https://developer.apple.com/documentation/foundation/httpcookie/samesitepolicy
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# sameSitePolicy

*Instance Property*

A Boolean value that indicates whether to restrict the cookie to requests sent back to the same site that created it.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var sameSitePolicy: HTTPCookieStringPolicy? { get }
```

## Discussion

Along with the policy values defined by [`HTTPCookieStringPolicy`](../httpcookiestringpolicy.md), this property may also be `nil`. In this case, cross-site requests include the cookie.

## See Also

### Securing cookies

- [`isHTTPOnly`](ishttponly.md) — A Boolean value that indicates whether the cookie should only be sent to HTTP servers.
- [`isSecure`](issecure.md) — A Boolean value that indicates whether the cookie may only be sent over secure channels.
- [`HTTPCookieStringPolicy`](../httpcookiestringpolicy.md) — Values that indicate whether to restrict the cookie to requests sent back to the same site that created it.
