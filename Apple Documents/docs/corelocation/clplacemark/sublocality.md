---
title: "subLocality"
path: /documentation/corelocation/clplacemark/sublocality
url: https://developer.apple.com/documentation/corelocation/clplacemark/sublocality
kind: property
module: Core Location
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# subLocality

*Instance Property*

Additional city-level information for the placemark.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
var subLocality: String? { get }
```

## Discussion

This property contains additional information, such as the name of the neighborhood or landmark associated with the placemark. It might also refer to a common name that’s associated with the location.

## See Also

### Getting the placemark details

- [`thoroughfare`](thoroughfare.md) — The street address associated with the placemark. *(deprecated)*
- [`subThoroughfare`](subthoroughfare.md) — Additional street-level information for the placemark. *(deprecated)*
- [`locality`](locality.md) — The city associated with the placemark. *(deprecated)*
- [`administrativeArea`](administrativearea.md) — The state or province associated with the placemark. *(deprecated)*
- [`subAdministrativeArea`](subadministrativearea.md) — Additional administrative area information for the placemark. *(deprecated)*
- [`postalCode`](postalcode.md) — The postal code associated with the placemark. *(deprecated)*
