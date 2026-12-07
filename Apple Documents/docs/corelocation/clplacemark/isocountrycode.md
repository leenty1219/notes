---
title: "isoCountryCode"
path: /documentation/corelocation/clplacemark/isocountrycode
url: https://developer.apple.com/documentation/corelocation/clplacemark/isocountrycode
kind: property
module: Core Location
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# isoCountryCode

*Instance Property*

The abbreviated country or region name.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
var isoCountryCode: String? { get }
```

## Discussion

This string is the standard abbreviation used to refer to the country or region. For example, if the placemark location is Apple’s headquarters, the value for this property would be the string “US”.

## See Also

### Getting the placemark’s country

- [`country`](country.md) — The name of the country or region associated with the placemark. *(deprecated)*
