---
title: "MapSelectableContentView"
path: /documentation/mapkit/mapselectablecontentview
url: https://developer.apple.com/documentation/mapkit/mapselectablecontentview
kind: struct
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, visionOS"
---

# MapSelectableContentView

*Structure*

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, visionOS

```swift
@MainActor @preconcurrency struct MapSelectableContentView<SelectionValue, Content> where SelectionValue : MapSelectable, Content : MapContent
```

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`View`](../swiftui/view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Structures

- [`DefaultUserAnnotationContent`](defaultuserannotationcontent.md) — A structure that represents the view to show at the user’s location on the map.
- [`EmptyMapContent`](emptymapcontent.md) — A map content element that doesn’t contain any content.
- [`MapProxy`](mapproxy.md) — A proxy for accessing sizing information about a given map view.
- [`MapReader`](mapreader.md) — A container view that defines its contents as a function of information about the first contained map.
- [`TupleMapContent`](tuplemapcontent.md) — A view created from a Swift tuple of map content values.
