---
title: "init(_:coordinate:anchor:accessoryAnchor:content:)"
path: /documentation/mapkit/annotation/init(_:coordinate:anchor:accessoryanchor:content:)-6rxmn
url: https://developer.apple.com/documentation/mapkit/annotation/init(_:coordinate:anchor:accessoryanchor:content:)-6rxmn
kind: init
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(_:coordinate:anchor:accessoryAnchor:content:)

*Initializer*

Creates an annotation that displays a view at a coordinate on the map.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
@MainActor @preconcurrency init(_ titleKey: LocalizedStringKey, coordinate: CLLocationCoordinate2D, anchor: UnitPoint = .center, accessoryAnchor: UnitPoint, @ViewBuilder content: () -> Content) where Label == Text
```

## Parameters

- `titleKey`: The localized string key to use to look up the title.
- `coordinate`: The coordinate position of the annotation.
- `anchor`: A [`UnitPoint`](../../swiftui/unitpoint.md) value that indicates how to position the content around the provided coordinate.
- `accessoryAnchor`: A [`UnitPoint`](../../swiftui/unitpoint.md) value that indicates how to place accessories around the provided content.
- `content`: The view to place on the map.

## See Also

### Creating annotations

- [`init(_:coordinate:anchor:accessoryAnchor:content:)`](init(__coordinate_anchor_accessoryanchor_content_)-14m3t~70b1a8.md) — Creates an annotation that displays a view at a coordinate on the map.
- [`init(coordinate:anchor:accessoryAnchor:content:label:)`](init(coordinate_anchor_accessoryanchor_content_label_)~84834c.md) — Creates an annotation that displays a view at a coordinate on the map.
- [`init(item:anchor:accessoryAnchor:content:)`](init(item_anchor_accessoryanchor_content_)~763cf9.md) — Creates an annotation that displays a view at a coordinate on the map.
- [`init(_:coordinate:anchor:content:)`](init(__coordinate_anchor_content_)-2w242~30ba10.md) — Creates an annotation that displays a view at a coordinate on the map.
- [`init(_:coordinate:anchor:content:)`](init(__coordinate_anchor_content_)-6wnoh~de6d24.md) — Creates an annotation that displays a view at a coordinate on the map using a title key, coordinate, anchor location, and view you provide.
- [`init(coordinate:anchor:content:label:)`](init(coordinate_anchor_content_label_)~743e5e.md) — Creates an annotation that displays a view on the map using coordinates, anchor location, view, and label you provide.
