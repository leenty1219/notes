---
title: "placemark"
path: /documentation/mapkit/mkreversegeocoder/placemark
url: https://developer.apple.com/documentation/mapkit/mkreversegeocoder/placemark
kind: property
module: MapKit
platforms: "iOS 3.2+ (deprecated 5.0), iPadOS 3.2+ (deprecated 5.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# placemark

*Instance Property*

The result of the reverse-geocoding operation.

**Availability:** iOS 3.2+ (deprecated 5.0), iPadOS 3.2+ (deprecated 5.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
@property (nonatomic, readonly) MKPlacemark * placemark;
```

## Discussion

The value of this property is `nil` by default. After a successful reverse-geocoding operation, it is set to the placemark object that was generated.

## See Also

### Accessing Reverse Geocoder Attributes

- [`delegate`](delegate.md) — The reverse geocoder’s delegate object. *(deprecated)*
- [`coordinate`](coordinate.md) — The coordinate whose placemark data you want to retrieve. *(deprecated)*
