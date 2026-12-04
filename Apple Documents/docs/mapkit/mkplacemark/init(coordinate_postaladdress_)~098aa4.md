---
title: "init(coordinate:postalAddress:)"
path: /documentation/mapkit/mkplacemark/init(coordinate:postaladdress:)
url: https://developer.apple.com/documentation/mapkit/mkplacemark/init(coordinate:postaladdress:)
kind: init
module: MapKit
platforms: "iOS 10.0+ (deprecated 26.0), iPadOS 10.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.12+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0), watchOS 3.0+ (deprecated 26.0)"
---

# init(coordinate:postalAddress:)

*Initializer*

Creates and returns a placemark object with the specified coordinate and postal address from the user’s Contacts database.

**Availability:** iOS 10.0+ (deprecated 26.0), iPadOS 10.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.12+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0), watchOS 3.0+ (deprecated 26.0)

```swift
init(coordinate: CLLocationCoordinate2D, postalAddress: CNPostalAddress)
```

## Parameters

- `coordinate`: The geographic coordinate to associate with the placemark.
- `postalAddress`: An object containing the address information from the Contacts framework.

## Return Value

An initialized [`MKPlacemark`](../mkplacemark.md) object.

## See Also

### Creating a placemark object

- [`init(coordinate:)`](init(coordinate_)~370c1a.md) — Creates and returns a placemark object using the specified coordinate. *(deprecated)*
- [`init(coordinate:addressDictionary:)`](init(coordinate_addressdictionary_)~9a423e.md) — Creates and returns a placemark object using the specified coordinate and Address Book dictionary. *(deprecated)*
