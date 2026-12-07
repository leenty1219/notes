---
title: "blendMode"
path: /documentation/swiftui/graphicscontext/blendmode-swift.property
url: https://developer.apple.com/documentation/swiftui/graphicscontext/blendmode-swift.property
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# blendMode

*Instance Property*

The blend mode used by drawing operations in the context.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var blendMode: GraphicsContext.BlendMode { get set }
```

## Discussion

Set this value to affect how any content that you subsequently draw into the context blends with content that’s already in the context. Use one of the [`GraphicsContext.BlendMode`](blendmode-swift.struct.md) values.

## See Also

### Setting opacity and the blend mode

- [`opacity`](opacity.md) — The opacity of drawing operations in the context.
- [`GraphicsContext.BlendMode`](blendmode-swift.struct.md) — The ways that a graphics context combines new content with background content.
