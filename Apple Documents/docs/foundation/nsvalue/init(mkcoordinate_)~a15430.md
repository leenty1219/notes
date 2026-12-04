---
title: "init(MKCoordinate:)"
path: /documentation/foundation/nsvalue/init(mkcoordinate:)
url: https://developer.apple.com/documentation/foundation/nsvalue/init(mkcoordinate:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# init(MKCoordinate:)

*Initializer*

Creates a new value object containing the specified CoreLocation geographic coordinate structure.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
init(MKCoordinate coordinate: CLLocationCoordinate2D)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
init(mkCoordinate coordinate: CLLocationCoordinate2D)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `coordinate`: The value for the new object.

## Return Value

A new value object that contains the geographic coordinate information.

## See Also

### Related Documentation

- [`CLLocationCoordinate2D`](../../corelocation/cllocationcoordinate2d.md) — The latitude and longitude associated with a location, specified using the WGS 84 reference frame.

### Working with Geographic Coordinate Values

- [`init(MKCoordinateSpan:)`](init(mkcoordinatespan_)~b4c614.md) — Creates a new value object containing the specified MapKit coordinate span structure.
- [`mkCoordinateValue`](mkcoordinatevalue.md) — The CoreLocation geographic coordinate structure representation of the value.
- [`mkCoordinateSpanValue`](mkcoordinatespanvalue.md) — The MapKit coordinate span structure representation of the value.
