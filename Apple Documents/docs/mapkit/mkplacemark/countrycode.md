---
title: "countryCode"
path: /documentation/mapkit/mkplacemark/countrycode
url: https://developer.apple.com/documentation/mapkit/mkplacemark/countrycode
kind: property
module: MapKit
platforms: "iOS 3.0+ (deprecated 26.0), iPadOS 3.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.9+ (deprecated 26.0), tvOS 9.2+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0), watchOS 2.0+ (deprecated 26.0)"
---

# countryCode

*Instance Property*

The abbreviated country or region name.

**Availability:** iOS 3.0+ (deprecated 26.0), iPadOS 3.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.9+ (deprecated 26.0), tvOS 9.2+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0), watchOS 2.0+ (deprecated 26.0)

```swift
var countryCode: String? { get }
```

## Discussion

This string is the standard abbreviation used to refer to the country or region. For example, if the placemark location was Apple’s headquarters, the value for this property would be the string “US”.
