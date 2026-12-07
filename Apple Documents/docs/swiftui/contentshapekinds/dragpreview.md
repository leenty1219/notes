---
title: "dragPreview"
path: /documentation/swiftui/contentshapekinds/dragpreview
url: https://developer.apple.com/documentation/swiftui/contentshapekinds/dragpreview
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+"
---

# dragPreview

*Type Property*

The kind for drag and drop previews.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+

```swift
static let dragPreview: ContentShapeKinds
```

## Mentioned in

- [Making a view into a drag source](../making-a-view-into-a-drag-source.md)

## Discussion

When using this kind, only the preview shape is affected. To control the shape used to hit-test and start the drag preview, use the `interaction` kind.

## See Also

### Getting shape kinds

- [`interaction`](interaction.md) — The kind for hit-testing and accessibility.
- [`contextMenuPreview`](contextmenupreview.md) — The kind for context menu previews.
- [`focusEffect`](focuseffect.md) — The kind for the focus effect.
- [`hoverEffect`](hovereffect.md) — The kind for hover effects.
- [`accessibility`](accessibility.md) — The kind for accessibility visuals and sorting.
