---
title: "DragDropPreviewsFormation"
path: /documentation/swiftui/dragdroppreviewsformation
url: https://developer.apple.com/documentation/swiftui/dragdroppreviewsformation
kind: struct
module: SwiftUI
platforms: "macOS 26.0+"
---

# DragDropPreviewsFormation

*Structure*

On macOS, describes the way the dragged previews are visually composed. Both drag sources and drop destination can specify their desired preview formation.

**Availability:** macOS 26.0+

```swift
struct DragDropPreviewsFormation
```

## Topics

### Type Properties

- [`default`](dragdroppreviewsformation/default.md) — System-determined composition.
- [`list`](dragdroppreviewsformation/list.md) — Drag images are laid out vertically, non-overlapping, and the left edges are aligned.
- [`none`](dragdroppreviewsformation/none.md) — Drag images maintain their set positions relative to each other.
- [`pile`](dragdroppreviewsformation/pile.md) — Drag images are placed on top of each other with random rotations.
- [`stack`](dragdroppreviewsformation/stack.md) — Drag images are laid out overlapping diagonally.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Describing preview formations

- [`dragPreviewsFormation(_:)`](view/dragpreviewsformation(__)~718714.md) — Describes the way dragged previews are visually composed.
- [`dropPreviewsFormation(_:)`](view/droppreviewsformation(__)~b0edf2.md) — Describes the way previews for a drop are composed.
