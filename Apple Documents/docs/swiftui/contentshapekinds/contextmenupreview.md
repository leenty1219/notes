---
title: "contextMenuPreview"
path: /documentation/swiftui/contentshapekinds/contextmenupreview
url: https://developer.apple.com/documentation/swiftui/contentshapekinds/contextmenupreview
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, tvOS 17.0+, visionOS 1.0+"
---

# contextMenuPreview

*Type Property*

The kind for context menu previews.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, tvOS 17.0+, visionOS 1.0+

```swift
static let contextMenuPreview: ContentShapeKinds
```

## Discussion

When using this kind, only the preview shape will be affected. To control the shape used to hit-test and start the context menu presentation, use the `.interaction` kind.

## See Also

### Getting shape kinds

- [`interaction`](interaction.md) — The kind for hit-testing and accessibility.
- [`dragPreview`](dragpreview.md) — The kind for drag and drop previews.
- [`focusEffect`](focuseffect.md) — The kind for the focus effect.
- [`hoverEffect`](hovereffect.md) — The kind for hover effects.
- [`accessibility`](accessibility.md) — The kind for accessibility visuals and sorting.
