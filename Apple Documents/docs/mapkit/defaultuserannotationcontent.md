---
title: "DefaultUserAnnotationContent"
path: /documentation/mapkit/defaultuserannotationcontent
url: https://developer.apple.com/documentation/mapkit/defaultuserannotationcontent
kind: struct
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# DefaultUserAnnotationContent

*Structure*

A structure that represents the view to show at the user’s location on the map.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency struct DefaultUserAnnotationContent
```

## Overview

Don’t use this type directly. Instead, MapKit creates this type on your behalf.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`View`](../swiftui/view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Structures

- [`EmptyMapContent`](emptymapcontent.md) — A map content element that doesn’t contain any content.
- [`MapProxy`](mapproxy.md) — A proxy for accessing sizing information about a given map view.
- [`MapReader`](mapreader.md) — A container view that defines its contents as a function of information about the first contained map.
- [`TupleMapContent`](tuplemapcontent.md) — A view created from a Swift tuple of map content values.
- [`MapSelectableContentView`](mapselectablecontentview.md)
