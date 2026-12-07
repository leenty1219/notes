---
title: "cookieWithProperties:"
path: /documentation/foundation/nshttpcookie/cookiewithproperties:
url: https://developer.apple.com/documentation/foundation/nshttpcookie/cookiewithproperties:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# cookieWithProperties:

*Type Method*

Creates and initializes an HTTP cookie object using the provided properties.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (NSHTTPCookie *) cookieWithProperties:(NSDictionary<NSString *,id> *) properties;
```

## Parameters

- `properties`: The properties for the new cookie object, expressed as key value pairs.

## Return Value

The newly created cookie object. Returns `nil` if the provided properties are invalid.

## Discussion

To successfully create a cookie, you must provide values for (at least) the [`path`](../httpcookiepropertykey/path.md), [`name`](../httpcookiepropertykey/name.md), and [`value`](../httpcookiepropertykey/value.md) keys, and either the [`originURL`](../httpcookiepropertykey/originurl.md) key or the [`domain`](../httpcookiepropertykey/domain.md) key.

See Accepting cookies for more information on the available cookie attribute constants and the constraints imposed on the values in the dictionary.

## See Also

### Creating cookies

- [`cookies(withResponseHeaderFields:for:)`](../httpcookie/cookies(withresponseheaderfields_for_)~5a2aaa.md) — Creates an array of HTTP cookies that corresponds to the provided response header fields for the provided URL.
- [`init(properties:)`](../httpcookie/init(properties_)~bba8e9.md) — Initializes an HTTP cookie object with the given cookie properties.
