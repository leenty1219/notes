---
title: "DropSession.LocalSession"
path: /documentation/swiftui/dropsession/localsession-swift.struct
url: https://developer.apple.com/documentation/swiftui/dropsession/localsession-swift.struct
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# DropSession.LocalSession

*Structure*

Describes the session originated within the app.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct LocalSession
```

## Topics

### Instance Methods

- [`draggedItemIDs(for:)`](localsession-swift.struct/draggeditemids(for_)~74b58f.md) — Provides an array of identifiers of the currently dragged items if available.

## See Also

### Getting drop session details

- [`id`](id-swift.property.md) — The unique identifier of the drop session.
- [`DropSession.ID`](id-swift.struct.md) — The identifier of a drag session.
- [`localSession`](localsession-swift.property.md) — Provides additional information about a session if it originated within the app.
- [`phase`](phase-swift.property.md) — The phase of the current drop session.
- [`DropSession.Phase`](phase-swift.enum.md) — The phase of the current drop session.
- [`suggestedOperations`](suggestedoperations.md) — Operations suggested by the drag source.
