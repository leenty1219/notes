---
title: "tint(_:)"
path: /documentation/mapkit/mapcontent/tint(_:)
url: https://developer.apple.com/documentation/mapkit/mapcontent/tint(_:)
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# tint(_:)

*Instance Method*

The tint shape style to apply to map content.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency func tint<S>(_ tint: S) -> some MapContent where S : ShapeStyle

```

## Parameters

- `tint`: The tint to apply.

## Return Value

Returns [`MapContent`](../mapcontent.md) with overlays drawn with the [`ShapeStyle`](../../swiftui/shapestyle.md) you specified.

## See Also

### Setting the content style

- [`foregroundStyle(_:)`](foregroundstyle(__)~a58dea.md) — Specifies the shape style used to fill content in drawing map overlays.
