---
title: "sameSiteLax"
path: /documentation/foundation/httpcookiestringpolicy/samesitelax
url: https://developer.apple.com/documentation/foundation/httpcookiestringpolicy/samesitelax
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# sameSiteLax

*Type Property*

A policy that allows certain cross-site requests to include the cookie.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static let sameSiteLax: HTTPCookieStringPolicy
```

## Discussion

When a cookie has this policy, a request includes the cookie if the request is “top-level,”, meaning one that changes the URL in the address bar.

## See Also

### Policies

- [`sameSiteStrict`](samesitestrict.md) — A policy that prohibits a cross-site request from including the cookie.
