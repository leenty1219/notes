---
title: "MKOverlayRenderer"
path: /documentation/mapkit/mkoverlayrenderer
url: https://developer.apple.com/documentation/mapkit/mkoverlayrenderer
kind: class
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# MKOverlayRenderer

*Class*

The shared infrastructure for drawing overlays on the map surface.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
class MKOverlayRenderer
```

## Overview

An overlay renderer draws the visual representation of an overlay object — that is, an object that conforms to the [`MKOverlay`](mkoverlay.md) protocol. This class defines the drawing infrastructure the map view uses. Subclasses need to override the [`draw(_:zoomScale:in:)`](mkoverlayrenderer/draw(__zoomscale_in_)~d71d8b.md) method to draw the contents of the overlay.

The MapKit framework provides several concrete instances of overlay renderers. Specifically, it provides renderers for each of the concrete overlay objects. You can use one of these existing renderers or define your own subclasses if you want to draw the overlay contents differently.

You can subclass `MKOverlayRenderer` to create overlays based on custom shapes, content, or drawing techniques. The only method subclasses need to override is the [`draw(_:zoomScale:in:)`](mkoverlayrenderer/draw(__zoomscale_in_)~d71d8b.md) method. However, if your class contains content that may not be ready for drawing right away, you need to also override the [`canDraw(_:zoomScale:)`](mkoverlayrenderer/candraw(__zoomscale_)~861415.md) method and use it to report when your class is ready and able to draw.

The map view may tile large overlays and distribute the rendering of each tile to separate threads. Therefore, the implementation of your [`draw(_:zoomScale:in:)`](mkoverlayrenderer/draw(__zoomscale_in_)~d71d8b.md) method needs to be safe to run from background threads and from multiple threads simultaneously.

## Topics

### Creating an overlay view

- [`init(overlay:)`](mkoverlayrenderer/init(overlay_)~14681f.md) — Creates and returns the overlay renderer and associates it with the specified overlay object.

### Attributes of the overlay

- [`overlay`](mkoverlayrenderer/overlay.md) — The overlay object containing the data for drawing.
- [`alpha`](mkoverlayrenderer/alpha.md) — The amount of transparency to apply to the overlay.
- [`contentScaleFactor`](mkoverlayrenderer/contentscalefactor.md) — The scale factor for drawing the overlay’s content.
- [`blendMode`](mkoverlayrenderer/blendmode.md) — The blend mode to apply to the overlay.

### Converting points on the map

- [`point(for:)`](mkoverlayrenderer/point(for_)~001099.md) — Returns the point in the overlay renderer’s drawing area corresponding to the specified point on the map.
- [`mapPoint(for:)`](mkoverlayrenderer/mappoint(for_)~839c0f.md) — Returns the point on the map that corresponds to the specified point in the overlay renderer’s drawing area.
- [`rect(for:)`](mkoverlayrenderer/rect(for_)~62b50c.md) — Returns the rectangle in the overlay renderer’s drawing area corresponding to the specified rectangle on the map.
- [`mapRect(for:)`](mkoverlayrenderer/maprect(for_)~c30368.md) — Returns the rectangle on the map that corresponds to the specified rectangle in the overlay renderer’s drawing area.

### Drawing the overlay

- [`canDraw(_:zoomScale:)`](mkoverlayrenderer/candraw(__zoomscale_)~861415.md) — Returns a Boolean value that indicates whether the overlay view is ready to draw its content.
- [`draw(_:zoomScale:in:)`](mkoverlayrenderer/draw(__zoomscale_in_)~d71d8b.md) — Draws the overlay’s contents at the specified location on the map.
- [`setNeedsDisplay()`](mkoverlayrenderer/setneedsdisplay().md) — Invalidates the entire contents of the overlay for all zoom scales.
- [`setNeedsDisplay(_:)`](mkoverlayrenderer/setneedsdisplay(__)~e38427.md) — Invalidates the specified portion of the overlay at all zoom scales.
- [`setNeedsDisplay(_:zoomScale:)`](mkoverlayrenderer/setneedsdisplay(__zoomscale_)~800bd2.md) — Invalidates the specified portion of the overlay, but only at the specified zoom scale.

### Types

- [`MKZoomScale`](mkzoomscale.md) — A scale factor to use in conjunction with a map.
- [`MKRoadWidthAtZoomScale(_:)`](mkroadwidthatzoomscale(__)~68fee1.md) — Returns the width (in screen points) of roads on a map at the specified zoom level.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`MKOverlayPathRenderer`](mkoverlaypathrenderer.md) — The visual representation of a path-based overlay.
- [`MKTileOverlayRenderer`](mktileoverlayrenderer.md) — The renderer for a tile overlay that handles the drawing of bitmap images on the map surface.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Shared behavior

- [`MKOverlay`](mkoverlay.md) — An interface for associating content with a specific map region.
- [`MKShape`](mkshape.md) — An abstract class that defines the basic properties for all shape-based overlay objects.
- [`MKMultiPoint`](mkmultipoint.md) — An abstract class that defines the common behavior that open and closed polygon overlays share.
- [`MKPlacemark`](mkplacemark.md) — A user-friendly description of a location on the map. *(deprecated)*
