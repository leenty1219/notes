---
title: "init(_:coordinate:anchor:content:)"
path: /documentation/mapkit/annotation/init(_:coordinate:anchor:content:)-2w242
url: https://developer.apple.com/documentation/mapkit/annotation/init(_:coordinate:anchor:content:)-2w242
kind: init
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(_:coordinate:anchor:content:)

*Initializer*

Creates an annotation that displays a view at a coordinate on the map.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency init(_ titleKey: LocalizedStringKey, coordinate: CLLocationCoordinate2D, anchor: UnitPoint = .center, @ViewBuilder content: () -> Content) where Label == Text
```

## Parameters

- `titleKey`: The localized string key to use to look up the title.
- `coordinate`: The coordinate position of the annotation.
- `anchor`: A [`UnitPoint`](../../swiftui/unitpoint.md) value that indicates how to position the content around the provided coordinate.
- `content`: The view to place on the map.

## See Also

### Creating annotations

- [`init(_:coordinate:anchor:accessoryAnchor:content:)`](init(__coordinate_anchor_accessoryanchor_content_)-6rxmn~1b3681.md) — Creates an annotation that displays a view at a coordinate on the map.
- [`init(_:coordinate:anchor:accessoryAnchor:content:)`](init(__coordinate_anchor_accessoryanchor_content_)-14m3t~70b1a8.md) — Creates an annotation that displays a view at a coordinate on the map.
- [`init(coordinate:anchor:accessoryAnchor:content:label:)`](init(coordinate_anchor_accessoryanchor_content_label_)~84834c.md) — Creates an annotation that displays a view at a coordinate on the map.
- [`init(item:anchor:accessoryAnchor:content:)`](init(item_anchor_accessoryanchor_content_)~763cf9.md) — Creates an annotation that displays a view at a coordinate on the map.
- [`init(_:coordinate:anchor:content:)`](init(__coordinate_anchor_content_)-6wnoh~de6d24.md) — Creates an annotation that displays a view at a coordinate on the map using a title key, coordinate, anchor location, and view you provide.
- [`init(coordinate:anchor:content:label:)`](init(coordinate_anchor_content_label_)~743e5e.md) — Creates an annotation that displays a view on the map using coordinates, anchor location, view, and label you provide.
