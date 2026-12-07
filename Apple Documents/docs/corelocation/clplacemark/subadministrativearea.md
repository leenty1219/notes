---
title: "subAdministrativeArea"
path: /documentation/corelocation/clplacemark/subadministrativearea
url: https://developer.apple.com/documentation/corelocation/clplacemark/subadministrativearea
kind: property
module: Core Location
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# subAdministrativeArea

*Instance Property*

Additional administrative area information for the placemark.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
var subAdministrativeArea: String? { get }
```

## Discussion

Subadministrative areas typically correspond to counties or other regions that are then organized into a larger administrative area or state. For example, if the placemark location is Apple’s headquarters, the value for this property would be the string “Santa Clara”, which is the county in California that contains the city of Cupertino.

## See Also

### Getting the placemark details

- [`thoroughfare`](thoroughfare.md) — The street address associated with the placemark. *(deprecated)*
- [`subThoroughfare`](subthoroughfare.md) — Additional street-level information for the placemark. *(deprecated)*
- [`locality`](locality.md) — The city associated with the placemark. *(deprecated)*
- [`subLocality`](sublocality.md) — Additional city-level information for the placemark. *(deprecated)*
- [`administrativeArea`](administrativearea.md) — The state or province associated with the placemark. *(deprecated)*
- [`postalCode`](postalcode.md) — The postal code associated with the placemark. *(deprecated)*
