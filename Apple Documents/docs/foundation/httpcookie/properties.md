---
title: "properties"
path: /documentation/foundation/httpcookie/properties
url: https://developer.apple.com/documentation/foundation/httpcookie/properties
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# properties

*Instance Property*

The cookie’s properties.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var properties: [HTTPCookiePropertyKey : Any]? { get }
```

## Discussion

This dictionary can be used with [`init(properties:)`](init(properties_)~bba8e9.md) (or [`cookieWithProperties:`](../nshttpcookie/cookiewithproperties_~3657f3.md) in Objective-C) to create an equivalent [`HTTPCookie`](../httpcookie.md) object.

See [`init(properties:)`](init(properties_)~bba8e9.md) for more information on the constraints imposed on the `properties` dictionary.

## See Also

### Accessing cookie properties as key-value pairs

- [`HTTPCookiePropertyKey`](../httpcookiepropertykey.md) — Constants that define the supported keys in a cookie attributes dictionary.
