---
title: "UserAnnotation"
path: /documentation/mapkit/userannotation
url: https://developer.apple.com/documentation/mapkit/userannotation
kind: struct
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# UserAnnotation

*Structure*

Displays the person’s current location on the map.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency struct UserAnnotation<Content> where Content : View
```

## Overview

Displays the person’s current location using the system styled user location indicator.

## Topics

### Creating a user annotation

- [`init()`](userannotation/init().md) — Creates an annotation that displays the person’s current location.
- [`init(anchor:)`](userannotation/init(anchor_)~4e53fb.md) — Creates an annotation that displays the person’s current location using the system styled user location indicator with the specified anchor point.
- [`init(anchor:content:)`](userannotation/init(anchor_content_)-8u3r4~54262c.md) — Creates an annotation that displays a person’s current location using the system styled user location indicator with the specified anchor point using a custom view.
- [`init(anchor:content:)`](userannotation/init(anchor_content_)-3e78j~62eb83.md) — Create an annotation that displays the person’s current location of the user using a custom view.

### Setting the visibility of the title and subtitle

- [`annotationTitles(_:)`](mapcontent/annotationtitles(__)~71021f.md) — Sets the visibility of titles for markers and annotations.
- [`annotationSubtitles(_:)`](mapcontent/annotationsubtitles(__)~eec8a5.md) — Sets the visibility of subtitles for markers and annotations.

### Information about a person’s location

- [`UserLocation`](userlocation.md) — A structure that contains Information about the person’s current location.

### Setting the overlay level

- [`mapOverlayLevel(level:)`](mapcontent/mapoverlaylevel(level_)~fc00e9.md) — Specifies the position of overlays relative to other map content.

### Setting the tag

- [`tag(_:)`](mapcontent/tag(__)~bd9eac.md) — Sets the unique tag value of this piece of map content.

### Type aliases

- [`Body`](mapcontent/body-swift.associatedtype.md) — The content and behavior of the view.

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
- [`Marker`](marker.md) — A balloon-shaped annotation that marks a map location.
