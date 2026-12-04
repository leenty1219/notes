---
title: "init(placemark:)"
path: /documentation/mapkit/mkmapitem/init(placemark:)
url: https://developer.apple.com/documentation/mapkit/mkmapitem/init(placemark:)
kind: init
module: MapKit
platforms: "iOS 6.0+ (deprecated 26.0), iPadOS 6.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.9+ (deprecated 26.0), tvOS 9.2+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0), watchOS 2.0+ (deprecated 26.0)"
---

# init(placemark:)

*Initializer*

Creates and returns a map item object using the specified placemark object.

**Availability:** iOS 6.0+ (deprecated 26.0), iPadOS 6.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.9+ (deprecated 26.0), tvOS 9.2+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0), watchOS 2.0+ (deprecated 26.0)

```swift
init(placemark: MKPlacemark)
```

## Parameters

- `placemark`: The placemark object corresponding to the desired map location. This parameter can’t be `nil`.

## Return Value

An initialized map item object.

## Discussion

Use this method to create a map item for an existing placemark. Don’t use it to create a map item representing the user’s location. To do that, use the [`forCurrentLocation()`](forcurrentlocation().md) method instead.

## See Also

### Creating map items

- [`forCurrentLocation()`](forcurrentlocation().md) — Creates and returns a singleton map item object representing the user’s location.
