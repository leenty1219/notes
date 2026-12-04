---
title: "HTTPCookie"
path: /documentation/foundation/httpcookie
url: https://developer.apple.com/documentation/foundation/httpcookie
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# HTTPCookie

*Class*

A representation of an HTTP cookie.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HTTPCookie
```

## Overview

An [`HTTPCookie`](httpcookie.md) object is immutable, initialized from a dictionary that contains the attributes of the cookie. This class supports two different cookie versions:

- Version 0: The original cookie format defined by Netscape. Most cookies are in this format.
- Version 1: The cookie format defined in [RFC 6265](https://tools.ietf.org/html/rfc6265), HTTP State Management Mechanism.

## Topics

### Creating cookies

- [`cookies(withResponseHeaderFields:for:)`](httpcookie/cookies(withresponseheaderfields_for_)~5a2aaa.md) — Creates an array of HTTP cookies that corresponds to the provided response header fields for the provided URL.
- [`init(properties:)`](httpcookie/init(properties_)~bba8e9.md) — Initializes an HTTP cookie object with the given cookie properties.

### Converting cookies to request headers

- [`requestHeaderFields(with:)`](httpcookie/requestheaderfields(with_)~aa2a41.md) — Converts an array of cookies to a dictionary of header fields.

### Getting cookie host properties

- [`domain`](httpcookie/domain.md) — The domain of the cookie.
- [`path`](httpcookie/path.md) — The cookie’s path.
- [`portList`](httpcookie/portlist.md) — The cookie’s port list.

### Getting cookie metadata

- [`name`](httpcookie/name.md) — The cookie’s name.
- [`value`](httpcookie/value.md) — The cookie’s string value.
- [`version`](httpcookie/version.md) — The cookie’s version.

### Determining cookie lifespan

- [`expiresDate`](httpcookie/expiresdate.md) — The cookie’s expiration date.
- [`isSessionOnly`](httpcookie/issessiononly.md) — A Boolean value that indicates whether the cookie should be discarded at the end of the session (regardless of expiration date).

### Securing cookies

- [`isHTTPOnly`](httpcookie/ishttponly.md) — A Boolean value that indicates whether the cookie should only be sent to HTTP servers.
- [`isSecure`](httpcookie/issecure.md) — A Boolean value that indicates whether the cookie may only be sent over secure channels.
- [`sameSitePolicy`](httpcookie/samesitepolicy.md) — A Boolean value that indicates whether to restrict the cookie to requests sent back to the same site that created it.
- [`HTTPCookieStringPolicy`](httpcookiestringpolicy.md) — Values that indicate whether to restrict the cookie to requests sent back to the same site that created it.

### Accessing cookie properties as key-value pairs

- [`properties`](httpcookie/properties.md) — The cookie’s properties.
- [`HTTPCookiePropertyKey`](httpcookiepropertykey.md) — Constants that define the supported keys in a cookie attributes dictionary.

### Getting user-readable cookie metadata

- [`comment`](httpcookie/comment.md) — The cookie’s comment string.
- [`commentURL`](httpcookie/commenturl.md) — The cookie’s comment URL.

### Accepting cookies

- [`HTTPCookie.AcceptPolicy`](httpcookie/acceptpolicy.md) — Cookie acceptance policies implemented by the [`HTTPCookieStorage`](httpcookiestorage.md) class.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Cookies

- [`HTTPCookieStorage`](httpcookiestorage.md) — A container that manages the storage of cookies.
