---
title: "renderer"
path: /documentation/swiftui/canvas/renderer
url: https://developer.apple.com/documentation/swiftui/canvas/renderer
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# renderer

*Instance Property*

The drawing callback that you use to draw into the canvas.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var renderer: (inout GraphicsContext, CGSize) -> Void
```

## Parameters

- `context`: The graphics context to draw into.
- `size`: The current size of the view.

## See Also

### Rendering

- [`rendersAsynchronously`](rendersasynchronously.md) — A Boolean that indicates whether the canvas can present its contents to its parent view asynchronously.
