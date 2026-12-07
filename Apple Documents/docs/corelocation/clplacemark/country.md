---
title: "country"
path: /documentation/corelocation/clplacemark/country
url: https://developer.apple.com/documentation/corelocation/clplacemark/country
kind: property
module: Core Location
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# country

*Instance Property*

The name of the country or region associated with the placemark.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
var country: String? { get }
```

## Discussion

If the placemark location is Apple’s headquarters, for example, the value for this property would be the string “United States”.

## See Also

### Getting the placemark’s country

- [`isoCountryCode`](isocountrycode.md) — The abbreviated country or region name. *(deprecated)*
