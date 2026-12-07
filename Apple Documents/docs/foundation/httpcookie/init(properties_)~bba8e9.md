---
title: "init(properties:)"
path: /documentation/foundation/httpcookie/init(properties:)
url: https://developer.apple.com/documentation/foundation/httpcookie/init(properties:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(properties:)

*Initializer*

Initializes an HTTP cookie object with the given cookie properties.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(properties: [HTTPCookiePropertyKey : Any])
```

## Parameters

- `properties`: The properties for the new cookie object, expressed as key-value pairs.

## Return Value

A new cookie object, with the given properies.

## Discussion

This initializer returns `nil` if the provided properties are invalid. To successfully create a cookie, you must provide values for (at least) the [`path`](../httpcookiepropertykey/path.md), [`name`](../httpcookiepropertykey/name.md), and [`value`](../httpcookiepropertykey/value.md) keys, and either the [`originURL`](../httpcookiepropertykey/originurl.md) key or the [`domain`](../httpcookiepropertykey/domain.md) key.

See Accepting cookies for more information on the available cookie attribute constants and the constraints imposed on the values in the dictionary.

## See Also

### Creating cookies

- [`cookies(withResponseHeaderFields:for:)`](cookies(withresponseheaderfields_for_)~5a2aaa.md) — Creates an array of HTTP cookies that corresponds to the provided response header fields for the provided URL.
