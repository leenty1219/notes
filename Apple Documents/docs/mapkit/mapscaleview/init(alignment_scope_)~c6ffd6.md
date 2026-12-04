---
title: "init(alignment:scope:)"
path: /documentation/mapkit/mapscaleview/init(alignment:scope:)
url: https://developer.apple.com/documentation/mapkit/mapscaleview/init(alignment:scope:)
kind: init
module: MapKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# init(alignment:scope:)

*Initializer*

Creates a scale view with the provided alignment and scope.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
@MainActor @preconcurrency init(alignment: HorizontalAlignment = .leading, scope: Namespace.ID? = nil)
```

## Parameters

- `alignment`: The alignment that describes the positioning of the scale view. The default is [`leading`](../../swiftui/horizontalalignment/leading.md).
- `scope`: A [`Namespace.ID`](../../swiftui/namespace/id.md) value that identifies this namespace and that you can use to associate this control with a map instance.

## Return Value

An initialized scale view.

## See Also

### Creating a map scale view

- [`init(anchorEdge:scope:)`](init(anchoredge_scope_)~6f89c3.md) — Creates a map scale view.
