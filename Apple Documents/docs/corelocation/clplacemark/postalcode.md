---
title: "postalCode"
path: /documentation/corelocation/clplacemark/postalcode
url: https://developer.apple.com/documentation/corelocation/clplacemark/postalcode
kind: property
module: Core Location
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# postalCode

*Instance Property*

The postal code associated with the placemark.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
var postalCode: String? { get }
```

## Discussion

If the placemark location is Apple’s headquarters, for example, the value for this property would be the string “95014”.

## See Also

### Getting the placemark details

- [`thoroughfare`](thoroughfare.md) — The street address associated with the placemark. *(deprecated)*
- [`subThoroughfare`](subthoroughfare.md) — Additional street-level information for the placemark. *(deprecated)*
- [`locality`](locality.md) — The city associated with the placemark. *(deprecated)*
- [`subLocality`](sublocality.md) — Additional city-level information for the placemark. *(deprecated)*
- [`administrativeArea`](administrativearea.md) — The state or province associated with the placemark. *(deprecated)*
- [`subAdministrativeArea`](subadministrativearea.md) — Additional administrative area information for the placemark. *(deprecated)*
