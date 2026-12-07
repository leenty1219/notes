---
title: "Annotation"
path: /documentation/mapkit/annotation
url: https://developer.apple.com/documentation/mapkit/annotation
kind: struct
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# Annotation

*Structure*

A customizable annotation used to indicate a location on a map.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency struct Annotation<Label, Content> where Label : View, Content : View
```

## Overview

Use this view to annotations in the closure you provide to the `content` parameter in the [`Map`](map.md) initializers.

## Topics

### Creating annotations

- [`init(_:coordinate:anchor:accessoryAnchor:content:)`](annotation/init(__coordinate_anchor_accessoryanchor_content_)-6rxmn~1b3681.md) — Creates an annotation that displays a view at a coordinate on the map.
- [`init(_:coordinate:anchor:accessoryAnchor:content:)`](annotation/init(__coordinate_anchor_accessoryanchor_content_)-14m3t~70b1a8.md) — Creates an annotation that displays a view at a coordinate on the map.
- [`init(coordinate:anchor:accessoryAnchor:content:label:)`](annotation/init(coordinate_anchor_accessoryanchor_content_label_)~84834c.md) — Creates an annotation that displays a view at a coordinate on the map.
- [`init(item:anchor:accessoryAnchor:content:)`](annotation/init(item_anchor_accessoryanchor_content_)~763cf9.md) — Creates an annotation that displays a view at a coordinate on the map.
- [`init(_:coordinate:anchor:content:)`](annotation/init(__coordinate_anchor_content_)-2w242~30ba10.md) — Creates an annotation that displays a view at a coordinate on the map.
- [`init(_:coordinate:anchor:content:)`](annotation/init(__coordinate_anchor_content_)-6wnoh~de6d24.md) — Creates an annotation that displays a view at a coordinate on the map using a title key, coordinate, anchor location, and view you provide.
- [`init(coordinate:anchor:content:label:)`](annotation/init(coordinate_anchor_content_label_)~743e5e.md) — Creates an annotation that displays a view on the map using coordinates, anchor location, view, and label you provide.

### Setting the visibility of the title and subtitle

- [`annotationTitles(_:)`](mapcontent/annotationtitles(__)~71021f.md) — Sets the visibility of titles for markers and annotations.
- [`annotationSubtitles(_:)`](mapcontent/annotationsubtitles(__)~eec8a5.md) — Sets the visibility of subtitles for markers and annotations.

### Setting the tag

- [`tag(_:)`](mapcontent/tag(__)~bd9eac.md) — Sets the unique tag value of this piece of map content.

### Type aliases

- [`Body`](mapcontent/body-swift.associatedtype.md) — The content and behavior of the view.

### Displaying place information

- [`mapItemDetailSelectionAccessory(_:)`](mapcontent/mapitemdetailselectionaccessory(__)~6f126e.md) — Specifies the selection accessory to display for the selected map item content.

### Initializers

- [`init(_:coordinate:anchor:accessoryAnchor:content:)`](annotation/init(__coordinate_anchor_accessoryanchor_content_)-8wi4r~c5ce82.md) — Creates an annotation that displays a view at a coordinate on the map.
- [`init(_:coordinate:anchor:content:)`](annotation/init(__coordinate_anchor_content_)-8k419~1c738a.md) — Creates an annotation that displays a view at a coordinate on the map.

## Relationships

### Conforms To

- [`MapContent`](mapcontent.md) — A protocol used to construct map content such as controls, markers, and annotations.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Annotations and overlays

- [`MapCircle`](mapcircle.md) — A circular overlay with a configurable radius that you center on a geographic coordinate.
- [`MapPolygon`](mappolygon.md) — A closed polygon overlay.
- [`MapPolyline`](mappolyline.md) — An open polygon overlay consisting of one or more connected line segments.
- [`Marker`](marker.md) — A balloon-shaped annotation that marks a map location.
- [`UserAnnotation`](userannotation.md) — Displays the person’s current location on the map.
