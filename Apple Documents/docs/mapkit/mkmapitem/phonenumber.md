---
title: "phoneNumber"
path: /documentation/mapkit/mkmapitem/phonenumber
url: https://developer.apple.com/documentation/mapkit/mkmapitem/phonenumber
kind: property
module: MapKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# phoneNumber

*Instance Property*

The phone number associated with a business at the specified location.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
var phoneNumber: String? { get set }
```

## Discussion

If there’s a relevant phone number associated with the location, such as for a business at the location, use this property to specify that value.

## See Also

### Accessing the map item attributes

- [`MKMapItem.Identifier`](identifier-swift.class.md) — A unique identifier for a place.
- [`alternateIdentifiers`](alternateidentifiers.md) — A set of alternative identifiers for a place.
- [`identifier`](identifier-swift.property.md) — A unique identifier for a place.
- [`isCurrentLocation`](iscurrentlocation.md) — A Boolean value that indicates whether the map item represents the user’s location.
- [`name`](name.md) — The descriptive name associated with the map item.
- [`placemark`](placemark.md) — The placemark object containing the location information. *(deprecated)*
- [`pointOfInterestCategory`](pointofinterestcategory.md) — The point-of-interest category for the map item.
- [`timeZone`](timezone.md) — The time zone of the specified location.
- [`url`](url.md) — The URL associated with the specified location.
