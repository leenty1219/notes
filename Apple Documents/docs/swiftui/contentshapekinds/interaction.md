---
title: "interaction"
path: /documentation/swiftui/contentshapekinds/interaction
url: https://developer.apple.com/documentation/swiftui/contentshapekinds/interaction
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# interaction

*Type Property*

The kind for hit-testing and accessibility.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static let interaction: ContentShapeKinds
```

## Discussion

Setting a content shape with this kind causes the view to hit-test using the specified shape.

## See Also

### Getting shape kinds

- [`dragPreview`](dragpreview.md) — The kind for drag and drop previews.
- [`contextMenuPreview`](contextmenupreview.md) — The kind for context menu previews.
- [`focusEffect`](focuseffect.md) — The kind for the focus effect.
- [`hoverEffect`](hovereffect.md) — The kind for hover effects.
- [`accessibility`](accessibility.md) — The kind for accessibility visuals and sorting.
