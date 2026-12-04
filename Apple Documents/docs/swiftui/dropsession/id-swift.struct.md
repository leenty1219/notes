---
title: "DropSession.ID"
path: /documentation/swiftui/dropsession/id-swift.struct
url: https://developer.apple.com/documentation/swiftui/dropsession/id-swift.struct
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# DropSession.ID

*Structure*

The identifier of a drag session.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct ID
```

## Topics

### Instance Methods

- [`matches(_:)`](id-swift.struct/matches(__)~d80d56.md) — Checks if the session value describes the same drag session as the object provided by AppKit.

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
- [`localSession`](localsession-swift.property.md) — Provides additional information about a session if it originated within the app.
- [`DropSession.LocalSession`](localsession-swift.struct.md) — Describes the session originated within the app.
- [`phase`](phase-swift.property.md) — The phase of the current drop session.
- [`DropSession.Phase`](phase-swift.enum.md) — The phase of the current drop session.
- [`suggestedOperations`](suggestedoperations.md) — Operations suggested by the drag source.
