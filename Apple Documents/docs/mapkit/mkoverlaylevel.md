---
title: "MKOverlayLevel"
path: /documentation/mapkit/mkoverlaylevel
url: https://developer.apple.com/documentation/mapkit/mkoverlaylevel
kind: enum
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 10.0+"
---

# MKOverlayLevel

*Enumeration*

Constants that indicate the position of overlays relative to other content.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 10.0+

```swift
enum MKOverlayLevel
```

## Topics

### Constants

- [`MKOverlayLevel.aboveRoads`](mkoverlaylevel/aboveroads.md) — Place the overlay above roadways but below map labels, shields, or point-of-interest icons.
- [`MKOverlayLevel.aboveLabels`](mkoverlaylevel/abovelabels.md) — Place the overlay above map labels, shields, or point-of-interest icons but below annotations and 3D projections of buildings.

### Initializers

- [`init(rawValue:)`](mkoverlaylevel/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing overlays

- [`overlays`](mkmapview/overlays.md) — The overlay objects associated with the map view.
- [`overlays(in:)`](mkmapview/overlays(in_)~94aabd.md) — Returns overlay objects in the specified level of the map.
- [`renderer(for:)`](mkmapview/renderer(for_)~0bf6ea.md) — Returns the renderer object for drawing the contents of the specified overlay object.
- [`view(for:)`](mkmapview/view(for_)-38z60~e68732.md) — Returns the view associated with the overlay object, if any. *(deprecated)*
