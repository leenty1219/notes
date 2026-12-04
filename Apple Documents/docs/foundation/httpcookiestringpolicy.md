---
title: "HTTPCookieStringPolicy"
path: /documentation/foundation/httpcookiestringpolicy
url: https://developer.apple.com/documentation/foundation/httpcookiestringpolicy
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# HTTPCookieStringPolicy

*Structure*

Values that indicate whether to restrict the cookie to requests sent back to the same site that created it.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct HTTPCookieStringPolicy
```

## Discussion

[RFC 6265](https://tools.ietf.org/html/draft-ietf-httpbis-cookie-same-site-00) defines “same site” as the registerable domain of a URI.

## Topics

### Creating a policy

- [`init(rawValue:)`](httpcookiestringpolicy/init(rawvalue_)~856649.md) — Creates an HTTP cookie string policy from the given raw string.

### Policies

- [`sameSiteStrict`](httpcookiestringpolicy/samesitestrict.md) — A policy that prohibits a cross-site request from including the cookie.
- [`sameSiteLax`](httpcookiestringpolicy/samesitelax.md) — A policy that allows certain cross-site requests to include the cookie.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Securing cookies

- [`isHTTPOnly`](httpcookie/ishttponly.md) — A Boolean value that indicates whether the cookie should only be sent to HTTP servers.
- [`isSecure`](httpcookie/issecure.md) — A Boolean value that indicates whether the cookie may only be sent over secure channels.
- [`sameSitePolicy`](httpcookie/samesitepolicy.md) — A Boolean value that indicates whether to restrict the cookie to requests sent back to the same site that created it.
