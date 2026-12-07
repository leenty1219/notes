---
title: "init(MKCoordinateSpan:)"
path: /documentation/foundation/nsvalue/init(mkcoordinatespan:)
url: https://developer.apple.com/documentation/foundation/nsvalue/init(mkcoordinatespan:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# init(MKCoordinateSpan:)

*Initializer*

Creates a new value object containing the specified MapKit coordinate span structure.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
init(MKCoordinateSpan span: MKCoordinateSpan)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
init(mkCoordinateSpan span: MKCoordinateSpan)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `span`: The value for the new object.

## Return Value

A new value object that contains the coordinate span information.

## See Also

### Related Documentation

- [`MKCoordinateSpan`](../../mapkit/mkcoordinatespan.md) — The width and height of a map region.

### Working with Geographic Coordinate Values

- [`init(MKCoordinate:)`](init(mkcoordinate_)~a15430.md) — Creates a new value object containing the specified CoreLocation geographic coordinate structure.
- [`mkCoordinateValue`](mkcoordinatevalue.md) — The CoreLocation geographic coordinate structure representation of the value.
- [`mkCoordinateSpanValue`](mkcoordinatespanvalue.md) — The MapKit coordinate span structure representation of the value.
