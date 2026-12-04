---
title: "administrativeArea"
path: /documentation/corelocation/clplacemark/administrativearea
url: https://developer.apple.com/documentation/corelocation/clplacemark/administrativearea
kind: property
module: Core Location
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# administrativeArea

*Instance Property*

The state or province associated with the placemark.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
var administrativeArea: String? { get }
```

## Discussion

The string in this property can be either the spelled out name of the administrative area or its designated abbreviation, if one exists. If the placemark location is Apple’s headquarters, for example, the value for this property would be the string “CA” or “California”.

## See Also

### Getting the placemark details

- [`thoroughfare`](thoroughfare.md) — The street address associated with the placemark. *(deprecated)*
- [`subThoroughfare`](subthoroughfare.md) — Additional street-level information for the placemark. *(deprecated)*
- [`locality`](locality.md) — The city associated with the placemark. *(deprecated)*
- [`subLocality`](sublocality.md) — Additional city-level information for the placemark. *(deprecated)*
- [`subAdministrativeArea`](subadministrativearea.md) — Additional administrative area information for the placemark. *(deprecated)*
- [`postalCode`](postalcode.md) — The postal code associated with the placemark. *(deprecated)*
