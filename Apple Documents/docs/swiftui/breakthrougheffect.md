---
title: "BreakthroughEffect"
path: /documentation/swiftui/breakthrougheffect
url: https://developer.apple.com/documentation/swiftui/breakthrougheffect
kind: struct
module: SwiftUI
platforms: "visionOS 26.0+"
---

# BreakthroughEffect

*Structure*

The way a presentation shows through content in front of it.

**Availability:** visionOS 26.0+

```swift
struct BreakthroughEffect
```

## Overview

In a volumetric scene, 3D models and other app content can end up between the person using your app and a sheet or popover. Breakthrough keeps the presentation legible anyway. Pass a value of this type to [`presentationBreakthroughEffect(_:)`](view/presentationbreakthrougheffect(__)~531c58.md) to choose how strongly it comes through:

```swift
Button("Show Details") {
    isShowingDetails = true
}
.popover(isPresented: $isShowingDetails) {
    DetailsView()
        .presentationBreakthroughEffect(.prominent)
}
```

Most system presentations already break through, so use this only when the default is too strong or too faint against your content. Only popovers can turn the effect off with [`none`](breakthrougheffect/none.md); passing that value for a sheet has no effect.

## Topics

### Type Properties

- [`automatic`](breakthrougheffect/automatic.md) — The system will choose the best effect for the type of element and its position within the scene. This might result in no breakthrough effect.
- [`none`](breakthrougheffect/none.md) — The element is clipped by occluding content. This is not supported when used to customize a sheet breakthrough effect.
- [`prominent`](breakthrougheffect/prominent.md) — The element is prominently revealed through occluding content.
- [`subtle`](breakthrougheffect/subtle.md) — The element is subtly blended over occluding content.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring passthrough

- [`preferredSurroundingsEffect(_:)`](view/preferredsurroundingseffect(__)~57a9a1.md) — Applies an effect to passthrough video.
- [`SurroundingsEffect`](surroundingseffect.md) — Effects that the system can apply to passthrough video.
- [`breakthroughEffect(_:)`](view/breakthrougheffect(__)~055dc8.md) — Ensures that the view is always visible to the user, even when other content is occluding it, like 3D models.
