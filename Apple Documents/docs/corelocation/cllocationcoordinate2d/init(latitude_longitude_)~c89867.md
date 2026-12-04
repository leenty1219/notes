---
title: "init(latitude:longitude:)"
path: /documentation/corelocation/cllocationcoordinate2d/init(latitude:longitude:)
url: https://developer.apple.com/documentation/corelocation/cllocationcoordinate2d/init(latitude:longitude:)
kind: init
module: Core Location
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(latitude:longitude:)

*Initializer*

Creates a location coordination object with the specified latitude and longitude values.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(latitude: CLLocationDegrees, longitude: CLLocationDegrees)
```

## Parameters

- `latitude`: The latitude of the coordinate.
- `longitude`: The longitude of the coordinate.

## See Also

### Creating a location coordinate

- [`init()`](init().md) — Creates a location coordinate object.
- [`CLLocationCoordinate2DMake(_:_:)`](../cllocationcoordinate2dmake(____)~30b45e.md) — Formats a latitude and longitude value into a coordinate data structure format.
