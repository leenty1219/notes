---
title: "mkCoordinateValue"
path: /documentation/foundation/nsvalue/mkcoordinatevalue
url: https://developer.apple.com/documentation/foundation/nsvalue/mkcoordinatevalue
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# mkCoordinateValue

*Instance Property*

The CoreLocation geographic coordinate structure representation of the value.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
var mkCoordinateValue: CLLocationCoordinate2D { get }
```

## See Also

### Related Documentation

- [`CLLocationCoordinate2D`](../../corelocation/cllocationcoordinate2d.md) — The latitude and longitude associated with a location, specified using the WGS 84 reference frame.

### Working with Geographic Coordinate Values

- [`init(MKCoordinate:)`](init(mkcoordinate_)~a15430.md) — Creates a new value object containing the specified CoreLocation geographic coordinate structure.
- [`init(MKCoordinateSpan:)`](init(mkcoordinatespan_)~b4c614.md) — Creates a new value object containing the specified MapKit coordinate span structure.
- [`mkCoordinateSpanValue`](mkcoordinatespanvalue.md) — The MapKit coordinate span structure representation of the value.
