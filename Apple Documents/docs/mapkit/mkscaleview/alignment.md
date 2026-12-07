---
title: "MKScaleView.Alignment"
path: /documentation/mapkit/mkscaleview/alignment
url: https://developer.apple.com/documentation/mapkit/mkscaleview/alignment
kind: enum
module: MapKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, tvOS 11.0+, visionOS 1.0+"
---

# MKScaleView.Alignment

*Enumeration*

Constants that indicate how the framework should align measurements.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, tvOS 11.0+, visionOS 1.0+

```swift
enum Alignment
```

## Topics

### Alignment options

- [`MKScaleView.Alignment.leading`](alignment/leading.md) — Scale measurements begin at the leading edge of the view.
- [`MKScaleView.Alignment.trailing`](alignment/trailing.md) — Scale measurements begin at the trailing edge of the view.
- [`MKScaleView.Alignment.center`](alignment/center.md) — Scale measurements appear horizontally centered within the view.

### Initializers

- [`init(rawValue:)`](alignment/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the scale view attributes

- [`mapView`](mapview.md) — The map view that provides the scale information to the scale view.
- [`scaleVisibility`](scalevisibility.md) — The visibility of the scale view.
- [`legendAlignment`](legendalignment.md) — The alignment of the distance information in the scale view.
