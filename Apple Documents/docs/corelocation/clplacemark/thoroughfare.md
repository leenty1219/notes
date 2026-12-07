---
title: "thoroughfare"
path: /documentation/corelocation/clplacemark/thoroughfare
url: https://developer.apple.com/documentation/corelocation/clplacemark/thoroughfare
kind: property
module: Core Location
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# thoroughfare

*Instance Property*

The street address associated with the placemark.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
var thoroughfare: String? { get }
```

## Discussion

The street address contains the street name. For example, if the placemark location is Apple’s headquarters, the value for this property would be the string “Apple Park Way”.

## See Also

### Getting the placemark details

- [`subThoroughfare`](subthoroughfare.md) — Additional street-level information for the placemark. *(deprecated)*
- [`locality`](locality.md) — The city associated with the placemark. *(deprecated)*
- [`subLocality`](sublocality.md) — Additional city-level information for the placemark. *(deprecated)*
- [`administrativeArea`](administrativearea.md) — The state or province associated with the placemark. *(deprecated)*
- [`subAdministrativeArea`](subadministrativearea.md) — Additional administrative area information for the placemark. *(deprecated)*
- [`postalCode`](postalcode.md) — The postal code associated with the placemark. *(deprecated)*
