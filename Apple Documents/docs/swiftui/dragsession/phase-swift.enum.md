---
title: "DragSession.Phase"
path: /documentation/swiftui/dragsession/phase-swift.enum
url: https://developer.apple.com/documentation/swiftui/dragsession/phase-swift.enum
kind: enum
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# DragSession.Phase

*Enumeration*

The phase of the current drag session

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
enum Phase
```

## Topics

### Enumeration Cases

- [`DragSession.Phase.active`](phase-swift.enum/active.md) — The drag has moved to a new location.
- [`DragSession.Phase.dataTransferCompleted`](phase-swift.enum/datatransfercompleted.md) — Dragged items have been transferred. You can remove temporary items, perform any cleanup if needed.
- [`DragSession.Phase.ended(_:)`](phase-swift.enum/ended(__)~672f70.md) — The drag has ended.
- [`DragSession.Phase.ending(_:)`](phase-swift.enum/ending(__)~521ae1.md) — The drag is about to finish.
- [`DragSession.Phase.initial`](phase-swift.enum/initial.md) — The drag session is about to begin

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
