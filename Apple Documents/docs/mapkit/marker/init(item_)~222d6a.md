---
title: "init(item:)"
path: /documentation/mapkit/marker/init(item:)
url: https://developer.apple.com/documentation/mapkit/marker/init(item:)
kind: init
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(item:)

*Initializer*

Creates a marker for a given map item using a MapKit-provided label.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency init(item: MKMapItem) where Label == Text
```

## Parameters

- `item`: An [`MKMapItem`](../mkmapitem.md) that provides a label for the marker.

## Discussion

MapKit composes a label using available information, such as the `name` property of `label`.

## See Also

### Creating a marker

- [`init(_:coordinate:)`](init(__coordinate_)-82942~67170a.md) — Creates a marker at the given location with the label you provide.
- [`init(_:image:coordinate:)`](init(__image_coordinate_)-36l1p~a7f262.md) — Creates a marker at the given location with the provided title and image resource to display as the balloon’s icon.
- [`init(_:systemImage:coordinate:)`](init(__systemimage_coordinate_)-50yl4~6d035d.md) — Creates a marker at the given location with the provided title and a system image the map displays as the balloon’s icon.
- [`init(_:coordinate:)`](init(__coordinate_)-8wxlv~90e763.md) — Creates a marker at the given location with the localized string key you provide.
- [`init(_:image:coordinate:)`](init(__image_coordinate_)-28mge~538aeb.md) — Creates a marker at the given location with the provided localized title and image resource to display as the balloon’s icon.
- [`init(_:monogram:coordinate:)`](init(__monogram_coordinate_)-2ojcy~283ece.md) — Creates a marker at the given location with the provided title key and monogram.
- [`init(_:monogram:coordinate:)`](init(__monogram_coordinate_)-21hql~1259df.md) — Creates a marker at the given location with the provided title string and monogram.
- [`init(_:systemImage:coordinate:)`](init(__systemimage_coordinate_)-2t4i0~deb665.md) — Creates a marker at the given location with a localized title, and a system image the map displays as the balloon’s icon.
- [`init(coordinate:label:)`](init(coordinate_label_)~c069d4.md) — Creates a marker at the given location with the provided label.
