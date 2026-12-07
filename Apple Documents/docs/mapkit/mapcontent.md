---
title: "MapContent"
path: /documentation/mapkit/mapcontent
url: https://developer.apple.com/documentation/mapkit/mapcontent
kind: protocol
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# MapContent

*Protocol*

A protocol used to construct map content such as controls, markers, and annotations.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency protocol MapContent
```

## Topics

### Accessing the view body

- [`body`](mapcontent/body-swift.property.md) — The content and behavior of the view.

### Supplying annotation titles

- [`annotationTitles(_:)`](mapcontent/annotationtitles(__)~71021f.md) — Sets the visibility of titles for markers and annotations.
- [`annotationSubtitles(_:)`](mapcontent/annotationsubtitles(__)~eec8a5.md) — Sets the visibility of subtitles for markers and annotations.

### Setting the content style

- [`foregroundStyle(_:)`](mapcontent/foregroundstyle(__)~a58dea.md) — Specifies the shape style used to fill content in drawing map overlays.
- [`tint(_:)`](mapcontent/tint(__)~6a3e35.md) — The tint shape style to apply to map content.

### Setting stroke properties

- [`stroke(_:lineWidth:)`](mapcontent/stroke(__linewidth_)~a42702.md) — Applies the given shape style to drawn map overlays using the line width you specify.
- [`stroke(_:style:)`](mapcontent/stroke(__style_)~d5a032.md) — Applies the given shape style to drawn map overlays using the stroke style you specify.
- [`stroke(lineWidth:)`](mapcontent/stroke(linewidth_)~53dcda.md) — Applies the given stoke drawn map overlays using the line width you specify.
- [`strokeStyle(style:)`](mapcontent/strokestyle(style_)~9ddd22.md) — Applies the given stroke style to drawn map overlays.

### Setting the overlay level

- [`mapOverlayLevel(level:)`](mapcontent/mapoverlaylevel(level_)~fc00e9.md) — Specifies the position of overlays relative to other map content.

### Associated types

- [`Body`](mapcontent/body-swift.associatedtype.md) — The content and behavior of the view.

### Displaying place information

- [`mapItemDetailSelectionAccessory(_:)`](mapcontent/mapitemdetailselectionaccessory(__)~6f126e.md) — Specifies the selection accessory to display for the selected map item content.

### Instance Methods

- [`tag(_:)`](mapcontent/tag(__)~bd9eac.md) — Sets the unique tag value of this piece of map content.

## Relationships

### Inherited By

- [`DynamicMapContent`](dynamicmapcontent.md) — A  type of view that generates views from an underlying collection of data.

### Conforming Types

- [`Annotation`](annotation.md) — A customizable annotation used to indicate a location on a map.
- [`AnyMapContent`](anymapcontent.md) — A type-erased map content.
- [`EmptyMapContent`](emptymapcontent.md) — A map content element that doesn’t contain any content.
- [`MapCircle`](mapcircle.md) — A circular overlay with a configurable radius that you center on a geographic coordinate.
- [`MapPolygon`](mappolygon.md) — A closed polygon overlay.
- [`MapPolyline`](mappolyline.md) — An open polygon overlay consisting of one or more connected line segments.
- [`Marker`](marker.md) — A balloon-shaped annotation that marks a map location.
- [`TupleMapContent`](tuplemapcontent.md) — A view created from a Swift tuple of map content values.
- [`UserAnnotation`](userannotation.md) — Displays the person’s current location on the map.

## See Also

### Protocols

- [`DynamicMapContent`](dynamicmapcontent.md) — A  type of view that generates views from an underlying collection of data.
- [`MapContentBuilder`](mapcontentbuilder.md) — A result builder that creates map content from closures you provide.
- [`MapContentView`](mapcontentview.md) — A view that contains content that displays on a map at a specific position, and that responds to specific interactions you specify.
