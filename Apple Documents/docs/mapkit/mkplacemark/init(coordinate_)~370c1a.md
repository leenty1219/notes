---
title: "init(coordinate:)"
path: /documentation/mapkit/mkplacemark/init(coordinate:)
url: https://developer.apple.com/documentation/mapkit/mkplacemark/init(coordinate:)
kind: init
module: MapKit
platforms: "iOS 10.0+ (deprecated 26.0), iPadOS 10.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.12+ (deprecated 26.0), tvOS 10.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0), watchOS 3.0+ (deprecated 26.0)"
---

# init(coordinate:)

*Initializer*

Creates and returns a placemark object using the specified coordinate.

**Availability:** iOS 10.0+ (deprecated 26.0), iPadOS 10.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.12+ (deprecated 26.0), tvOS 10.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0), watchOS 3.0+ (deprecated 26.0)

```swift
init(coordinate: CLLocationCoordinate2D)
```

## Parameters

- `coordinate`: The geographic coordinate to associate with the placemark.

## Return Value

An initialized [`MKPlacemark`](../mkplacemark.md) object.

## Discussion

This method doesn’t fill in any of the other inherited properties describing the location.

## See Also

### Creating a placemark object

- [`init(coordinate:postalAddress:)`](init(coordinate_postaladdress_)~098aa4.md) — Creates and returns a placemark object with the specified coordinate and postal address from the user’s Contacts database. *(deprecated)*
- [`init(coordinate:addressDictionary:)`](init(coordinate_addressdictionary_)~9a423e.md) — Creates and returns a placemark object using the specified coordinate and Address Book dictionary. *(deprecated)*
