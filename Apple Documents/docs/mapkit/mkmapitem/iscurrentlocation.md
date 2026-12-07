---
title: "isCurrentLocation"
path: /documentation/mapkit/mkmapitem/iscurrentlocation
url: https://developer.apple.com/documentation/mapkit/mkmapitem/iscurrentlocation
kind: property
module: MapKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# isCurrentLocation

*Instance Property*

A Boolean value that indicates whether the map item represents the user’s location.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
var isCurrentLocation: Bool { get }
```

## Discussion

If the value of this property is [`true`](../../swift/true.md), the map item represents the user’s location, and the value in the [`placemark`](placemark.md) property is `nil`.

## See Also

### Accessing the map item attributes

- [`MKMapItem.Identifier`](identifier-swift.class.md) — A unique identifier for a place.
- [`alternateIdentifiers`](alternateidentifiers.md) — A set of alternative identifiers for a place.
- [`identifier`](identifier-swift.property.md) — A unique identifier for a place.
- [`name`](name.md) — The descriptive name associated with the map item.
- [`placemark`](placemark.md) — The placemark object containing the location information. *(deprecated)*
- [`pointOfInterestCategory`](pointofinterestcategory.md) — The point-of-interest category for the map item.
- [`phoneNumber`](phonenumber.md) — The phone number associated with a business at the specified location.
- [`timeZone`](timezone.md) — The time zone of the specified location.
- [`url`](url.md) — The URL associated with the specified location.
