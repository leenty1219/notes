---
title: "HTTPCookiePropertyKey"
path: /documentation/foundation/httpcookiepropertykey
url: https://developer.apple.com/documentation/foundation/httpcookiepropertykey
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# HTTPCookiePropertyKey

*Structure*

Constants that define the supported keys in a cookie attributes dictionary.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct HTTPCookiePropertyKey
```

## Topics

### Cookie property keys

- [`comment`](httpcookiepropertykey/comment.md) — An `NSString` object containing the comment for the cookie.
- [`commentURL`](httpcookiepropertykey/commenturl.md) — An `NSURL` object or `NSString` object containing the comment URL for the cookie.
- [`discard`](httpcookiepropertykey/discard.md) — An `NSString` object stating whether the cookie should be discarded at the end of the session.
- [`domain`](httpcookiepropertykey/domain.md) — An `NSString` object containing the domain for the cookie.
- [`expires`](httpcookiepropertykey/expires.md) — An `NSDate` object or `NSString` object specifying the expiration date for the cookie.
- [`maximumAge`](httpcookiepropertykey/maximumage.md) — An `NSString` object containing an integer value stating how long in seconds the cookie should be kept, at most.
- [`name`](httpcookiepropertykey/name.md) — An `NSString` object containing the name of the cookie (required).
- [`originURL`](httpcookiepropertykey/originurl.md) — An NSURL or `NSString` object containing the URL that set this cookie.
- [`path`](httpcookiepropertykey/path.md) — An `NSString` object containing the path for the cookie.
- [`port`](httpcookiepropertykey/port.md) — An `NSString` object containing comma-separated integer values specifying the ports for the cookie.
- [`sameSitePolicy`](httpcookiepropertykey/samesitepolicy.md) — A string indicating the same-site policy for the cookie.
- [`secure`](httpcookiepropertykey/secure.md) — An `NSString` object indicating that the cookie should be transmitted only over secure channels.
- [`value`](httpcookiepropertykey/value.md) — An `NSString` object containing the value of the cookie.
- [`version`](httpcookiepropertykey/version.md) — An `NSString` object that specifies the version of the cookie.

### Creating custom cookie property keys

- [`init(_:)`](httpcookiepropertykey/init(__)~00a2b9.md) — Creates an HTTP cookie property key using the given string.
- [`init(rawValue:)`](httpcookiepropertykey/init(rawvalue_)~856649.md) — Creates an HTTP cookie property key using the given string.

### Type Properties

- [`setByJavaScript`](httpcookiepropertykey/setbyjavascript.md) — An NSString object indicating that the cookie is set via JavaScript.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing cookie properties as key-value pairs

- [`properties`](httpcookie/properties.md) — The cookie’s properties.
