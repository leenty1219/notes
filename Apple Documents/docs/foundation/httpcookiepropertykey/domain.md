---
title: "domain"
path: /documentation/foundation/httpcookiepropertykey/domain
url: https://developer.apple.com/documentation/foundation/httpcookiepropertykey/domain
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# domain

*Type Property*

An `NSString` object containing the domain for the cookie.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let domain: HTTPCookiePropertyKey
```

## Discussion

If this cookie attribute is missing, the domain is inferred from the value for `NSHTTPCookieOriginURL`. If you do not specify a value for `NSHTTPCookieOriginURL`, you *must* specify a value for `NSHTTPCookieDomain`.

## See Also

### Cookie property keys

- [`comment`](comment.md) — An `NSString` object containing the comment for the cookie.
- [`commentURL`](commenturl.md) — An `NSURL` object or `NSString` object containing the comment URL for the cookie.
- [`discard`](discard.md) — An `NSString` object stating whether the cookie should be discarded at the end of the session.
- [`expires`](expires.md) — An `NSDate` object or `NSString` object specifying the expiration date for the cookie.
- [`maximumAge`](maximumage.md) — An `NSString` object containing an integer value stating how long in seconds the cookie should be kept, at most.
- [`name`](name.md) — An `NSString` object containing the name of the cookie (required).
- [`originURL`](originurl.md) — An NSURL or `NSString` object containing the URL that set this cookie.
- [`path`](path.md) — An `NSString` object containing the path for the cookie.
- [`port`](port.md) — An `NSString` object containing comma-separated integer values specifying the ports for the cookie.
- [`sameSitePolicy`](samesitepolicy.md) — A string indicating the same-site policy for the cookie.
- [`secure`](secure.md) — An `NSString` object indicating that the cookie should be transmitted only over secure channels.
- [`value`](value.md) — An `NSString` object containing the value of the cookie.
- [`version`](version.md) — An `NSString` object that specifies the version of the cookie.
