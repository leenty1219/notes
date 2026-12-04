---
title: "DropSession.Phase"
path: /documentation/swiftui/dropsession/phase-swift.enum
url: https://developer.apple.com/documentation/swiftui/dropsession/phase-swift.enum
kind: enum
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# DropSession.Phase

*Enumeration*

The phase of the current drop session.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
enum Phase
```

## Topics

### Enumeration Cases

- [`DropSession.Phase.active`](phase-swift.enum/active.md) — The drop session is active inside the drop destination.
- [`DropSession.Phase.dataTransferCompleted`](phase-swift.enum/datatransfercompleted.md) — Dragged items have been transferred. You can remove temporary items, perform any cleanup if needed.
- [`DropSession.Phase.ended(_:)`](phase-swift.enum/ended(__)~672f70.md) — The drop has ended.
- [`DropSession.Phase.entering`](phase-swift.enum/entering.md) — The drop session is entering the drop destination.
- [`DropSession.Phase.exiting`](phase-swift.enum/exiting.md) — The drop session has exited the drop destination.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting drop session details

- [`id`](id-swift.property.md) — The unique identifier of the drop session.
- [`DropSession.ID`](id-swift.struct.md) — The identifier of a drag session.
- [`localSession`](localsession-swift.property.md) — Provides additional information about a session if it originated within the app.
- [`DropSession.LocalSession`](localsession-swift.struct.md) — Describes the session originated within the app.
- [`phase`](phase-swift.property.md) — The phase of the current drop session.
- [`suggestedOperations`](suggestedoperations.md) — Operations suggested by the drag source.
