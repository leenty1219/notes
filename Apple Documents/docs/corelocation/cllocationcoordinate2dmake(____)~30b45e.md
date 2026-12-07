---
title: "CLLocationCoordinate2DMake(_:_:)"
path: /documentation/corelocation/cllocationcoordinate2dmake(_:_:)
url: https://developer.apple.com/documentation/corelocation/cllocationcoordinate2dmake(_:_:)
kind: func
module: Core Location
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CLLocationCoordinate2DMake(_:_:)

*Function*

Formats a latitude and longitude value into a coordinate data structure format.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CLLocationCoordinate2DMake(_ latitude: CLLocationDegrees, _ longitude: CLLocationDegrees) -> CLLocationCoordinate2D
```

## Parameters

- `latitude`: The latitude for the new coordinate.
- `longitude`: The longitude for the new coordinate.

## Return Value

A coordinate structure encompassing the latitude and longitude values.

## See Also

### Creating a location coordinate

- [`init()`](cllocationcoordinate2d/init().md) — Creates a location coordinate object.
- [`init(latitude:longitude:)`](cllocationcoordinate2d/init(latitude_longitude_)~c89867.md) — Creates a location coordination object with the specified latitude and longitude values.
