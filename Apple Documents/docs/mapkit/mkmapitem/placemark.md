---
title: "placemark"
path: /documentation/mapkit/mkmapitem/placemark
url: https://developer.apple.com/documentation/mapkit/mkmapitem/placemark
kind: property
module: MapKit
platforms: "iOS 6.0+ (deprecated 26.0), iPadOS 6.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.9+ (deprecated 26.0), tvOS 9.2+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0), watchOS 2.0+ (deprecated 26.0)"
---

# placemark

*Instance Property*

The placemark object containing the location information.

**Availability:** iOS 6.0+ (deprecated 26.0), iPadOS 6.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.9+ (deprecated 26.0), tvOS 9.2+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0), watchOS 2.0+ (deprecated 26.0)

```swift
var placemark: MKPlacemark { get }
```

## Discussion

If you create the map item using the [`forCurrentLocation()`](forcurrentlocation().md) method, the value of this property is `nil` and the [`isCurrentLocation`](iscurrentlocation.md) property is [`true`](../../swift/true.md).

## See Also

### Accessing the map item attributes

- [`MKMapItem.Identifier`](identifier-swift.class.md) — A unique identifier for a place.
- [`alternateIdentifiers`](alternateidentifiers.md) — A set of alternative identifiers for a place.
- [`identifier`](identifier-swift.property.md) — A unique identifier for a place.
- [`isCurrentLocation`](iscurrentlocation.md) — A Boolean value that indicates whether the map item represents the user’s location.
- [`name`](name.md) — The descriptive name associated with the map item.
- [`pointOfInterestCategory`](pointofinterestcategory.md) — The point-of-interest category for the map item.
- [`phoneNumber`](phonenumber.md) — The phone number associated with a business at the specified location.
- [`timeZone`](timezone.md) — The time zone of the specified location.
- [`url`](url.md) — The URL associated with the specified location.
