---
title: "clipBoundingRect"
path: /documentation/swiftui/graphicscontext/clipboundingrect
url: https://developer.apple.com/documentation/swiftui/graphicscontext/clipboundingrect
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# clipBoundingRect

*Instance Property*

The bounding rectangle of the intersection of all current clip shapes in the current user space.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var clipBoundingRect: CGRect { get }
```

## See Also

### Masking

- [`clip(to:style:options:)`](clip(to_style_options_)~fe23be.md) — Adds a path to the context’s array of clip shapes.
- [`clipToLayer(opacity:options:content:)`](cliptolayer(opacity_options_content_)~bf4080.md) — Adds a clip shape that you define in a new layer to the context’s array of clip shapes.
- [`GraphicsContext.ClipOptions`](clipoptions.md) — Options that affect the use of clip shapes.
