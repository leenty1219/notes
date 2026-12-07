---
title: "url"
path: /documentation/mapkit/mkmapitem/url
url: https://developer.apple.com/documentation/mapkit/mkmapitem/url
kind: property
module: MapKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# url

*Instance Property*

The URL associated with the specified location.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
var url: URL? { get set }
```

## Discussion

If there’s a relevant URL associated with the location, such as for a business at the location, use this property to specify that value.

## See Also

### Accessing the map item attributes

- [`MKMapItem.Identifier`](identifier-swift.class.md) — A unique identifier for a place.
- [`alternateIdentifiers`](alternateidentifiers.md) — A set of alternative identifiers for a place.
- [`identifier`](identifier-swift.property.md) — A unique identifier for a place.
- [`isCurrentLocation`](iscurrentlocation.md) — A Boolean value that indicates whether the map item represents the user’s location.
- [`name`](name.md) — The descriptive name associated with the map item.
- [`placemark`](placemark.md) — The placemark object containing the location information. *(deprecated)*
- [`pointOfInterestCategory`](pointofinterestcategory.md) — The point-of-interest category for the map item.
- [`phoneNumber`](phonenumber.md) — The phone number associated with a business at the specified location.
- [`timeZone`](timezone.md) — The time zone of the specified location.
