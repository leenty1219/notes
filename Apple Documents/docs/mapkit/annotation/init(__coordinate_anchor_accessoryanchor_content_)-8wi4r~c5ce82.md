---
title: "init(_:coordinate:anchor:accessoryAnchor:content:)"
path: /documentation/mapkit/annotation/init(_:coordinate:anchor:accessoryanchor:content:)-8wi4r
url: https://developer.apple.com/documentation/mapkit/annotation/init(_:coordinate:anchor:accessoryanchor:content:)-8wi4r
kind: init
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(_:coordinate:anchor:accessoryAnchor:content:)

*Initializer*

Creates an annotation that displays a view at a coordinate on the map.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
@MainActor @preconcurrency init(_ titleResource: LocalizedStringResource, coordinate: CLLocationCoordinate2D, anchor: UnitPoint = .center, accessoryAnchor: UnitPoint, @ViewBuilder content: () -> Content) where Label == Text
```

## Parameters

- `titleResource`: The localized string for the title.
- `coordinate`: The coordinate to display the annotation at.
- `anchor`: How to place the content around the provided coordinate.
- `accessoryAnchor`: How to place accessories around the provided content.
- `content`: The view to place on the map.
