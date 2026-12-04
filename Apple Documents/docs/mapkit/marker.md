---
title: "Marker"
path: /documentation/mapkit/marker
url: https://developer.apple.com/documentation/mapkit/marker
kind: struct
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# Marker

*Structure*

A balloon-shaped annotation that marks a map location.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency struct Marker<Label> where Label : View
```

## Overview

Use this view to create marker instances in the closure you provide to the `content` parameter in the [`Map`](map.md) initializers.

## Topics

### Creating a marker

- [`init(_:coordinate:)`](marker/init(__coordinate_)-82942~67170a.md) — Creates a marker at the given location with the label you provide.
- [`init(_:image:coordinate:)`](marker/init(__image_coordinate_)-36l1p~a7f262.md) — Creates a marker at the given location with the provided title and image resource to display as the balloon’s icon.
- [`init(_:systemImage:coordinate:)`](marker/init(__systemimage_coordinate_)-50yl4~6d035d.md) — Creates a marker at the given location with the provided title and a system image the map displays as the balloon’s icon.
- [`init(_:coordinate:)`](marker/init(__coordinate_)-8wxlv~90e763.md) — Creates a marker at the given location with the localized string key you provide.
- [`init(_:image:coordinate:)`](marker/init(__image_coordinate_)-28mge~538aeb.md) — Creates a marker at the given location with the provided localized title and image resource to display as the balloon’s icon.
- [`init(_:monogram:coordinate:)`](marker/init(__monogram_coordinate_)-2ojcy~283ece.md) — Creates a marker at the given location with the provided title key and monogram.
- [`init(_:monogram:coordinate:)`](marker/init(__monogram_coordinate_)-21hql~1259df.md) — Creates a marker at the given location with the provided title string and monogram.
- [`init(_:systemImage:coordinate:)`](marker/init(__systemimage_coordinate_)-2t4i0~deb665.md) — Creates a marker at the given location with a localized title, and a system image the map displays as the balloon’s icon.
- [`init(coordinate:label:)`](marker/init(coordinate_label_)~c069d4.md) — Creates a marker at the given location with the provided label.
- [`init(item:)`](marker/init(item_)~222d6a.md) — Creates a marker for a given map item using a MapKit-provided label.

### Setting the visibility of the title and subtitle

- [`annotationTitles(_:)`](mapcontent/annotationtitles(__)~71021f.md) — Sets the visibility of titles for markers and annotations.
- [`annotationSubtitles(_:)`](mapcontent/annotationsubtitles(__)~eec8a5.md) — Sets the visibility of subtitles for markers and annotations.

### Styling the marker

- [`tint(_:)`](mapcontent/tint(__)~6a3e35.md) — The tint shape style to apply to map content.

### Setting the tag

- [`tag(_:)`](mapcontent/tag(__)~bd9eac.md) — Sets the unique tag value of this piece of map content.

### Type aliases

- [`Body`](mapcontent/body-swift.associatedtype.md) — The content and behavior of the view.

### Displaying place information

- [`mapItemDetailSelectionAccessory(_:)`](mapcontent/mapitemdetailselectionaccessory(__)~6f126e.md) — Specifies the selection accessory to display for the selected map item content.

### Initializers

- [`init(_:coordinate:)`](marker/init(__coordinate_)-3bjj6~df9941.md) — Creates a marker at the given location.
- [`init(_:image:coordinate:)`](marker/init(__image_coordinate_)-1q3pz~30bc15.md) — Creates a marker at the given location with an image displayed as the balloon’s icon.
- [`init(_:monogram:coordinate:)`](marker/init(__monogram_coordinate_)-77k4r~4dd29f.md) — Creates a marker at the given location with a monogram displayed as the balloon’s icon.
- [`init(_:systemImage:coordinate:)`](marker/init(__systemimage_coordinate_)-18xnl~eb2512.md) — Creates a marker at the given location with a system image displayed as the balloon’s icon.

## Relationships

### Conforms To

- [`MapContent`](mapcontent.md) — A protocol used to construct map content such as controls, markers, and annotations.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Annotations and overlays

- [`Annotation`](annotation.md) — A customizable annotation used to indicate a location on a map.
- [`MapCircle`](mapcircle.md) — A circular overlay with a configurable radius that you center on a geographic coordinate.
- [`MapPolygon`](mappolygon.md) — A closed polygon overlay.
- [`MapPolyline`](mappolyline.md) — An open polygon overlay consisting of one or more connected line segments.
- [`UserAnnotation`](userannotation.md) — Displays the person’s current location on the map.
