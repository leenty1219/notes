---
title: "EmptyMapContent"
path: /documentation/mapkit/emptymapcontent
url: https://developer.apple.com/documentation/mapkit/emptymapcontent
kind: struct
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# EmptyMapContent

*Structure*

A map content element that doesn’t contain any content.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency struct EmptyMapContent
```

## Topics

### Creating an empty map content structure

- [`init()`](emptymapcontent/init().md) — Creates an empty map content element.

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

### Structures

- [`DefaultUserAnnotationContent`](defaultuserannotationcontent.md) — A structure that represents the view to show at the user’s location on the map.
- [`MapProxy`](mapproxy.md) — A proxy for accessing sizing information about a given map view.
- [`MapReader`](mapreader.md) — A container view that defines its contents as a function of information about the first contained map.
- [`TupleMapContent`](tuplemapcontent.md) — A view created from a Swift tuple of map content values.
- [`MapSelectableContentView`](mapselectablecontentview.md)
