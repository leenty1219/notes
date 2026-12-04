---
title: "init(anchorEdge:scope:)"
path: /documentation/mapkit/mapscaleview/init(anchoredge:scope:)
url: https://developer.apple.com/documentation/mapkit/mapscaleview/init(anchoredge:scope:)
kind: init
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS"
---

# init(anchorEdge:scope:)

*Initializer*

Creates a map scale view.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS

```swift
@MainActor @preconcurrency init(anchorEdge: HorizontalEdge = .leading, scope: Namespace.ID? = nil)
```

## Parameters

- `anchorEdge`: The fixed edge the scale grows and shrinks from. Use this outside of [`mapControls(_:)`](../../swiftui/view/mapcontrols(__)~35e3ef.md) view modifier.
- `scope`: A [`Namespace.ID`](../../swiftui/namespace/id.md) value that identifies this namespace and that you can use to associate this control with a map instance.

## See Also

### Creating a map scale view

- [`init(alignment:scope:)`](init(alignment_scope_)~c6ffd6.md) — Creates a scale view with the provided alignment and scope.
