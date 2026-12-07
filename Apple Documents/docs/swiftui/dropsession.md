---
title: "DropSession"
path: /documentation/swiftui/dropsession
url: https://developer.apple.com/documentation/swiftui/dropsession
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# DropSession

*Structure*

A description of a drop that is in progress.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct DropSession
```

## Overview

Read [`location`](dropsession/location.md) to find where the drop landed, [`itemsCount`](dropsession/itemscount.md) for how many items it carries, and [`phase`](dropsession/phase-swift.property.md) to follow the drag through its lifecycle.

The following example animates a drop at the point of the drop:

```swift
Color.pink
    .frame(width: 400, height: 400)
    .dropDestination(for: String.self) { titles, session in
        process(titles: titles)
    }
```

To follow a drag while its phases change, apply [`onDropSessionUpdated(_:)`](view/ondropsessionupdated(__)~13d86f.md).

Use [`localSession`](dropsession/localsession-swift.property.md) to recognize a drag that started inside your own app. It is `nil` for a drag that came from elsewhere.

## Topics

### Getting drop session details

- [`id`](dropsession/id-swift.property.md) — The unique identifier of the drop session.
- [`DropSession.ID`](dropsession/id-swift.struct.md) — The identifier of a drag session.
- [`localSession`](dropsession/localsession-swift.property.md) — Provides additional information about a session if it originated within the app.
- [`DropSession.LocalSession`](dropsession/localsession-swift.struct.md) — Describes the session originated within the app.
- [`phase`](dropsession/phase-swift.property.md) — The phase of the current drop session.
- [`DropSession.Phase`](dropsession/phase-swift.enum.md) — The phase of the current drop session.
- [`suggestedOperations`](dropsession/suggestedoperations.md) — Operations suggested by the drag source.

### Getting drop details

- [`itemsCount`](dropsession/itemscount.md) — Number of items for the drop.
- [`location`](dropsession/location.md) — Location of drop in the local coordinate space
- [`size`](dropsession/size.md) — Size of the drop destination view.

### Supporting reordering

- [`reorderDestination(for:in:)`](dropsession/reorderdestination(for_in_)~6e1a1e.md) — Provides the destination value of a reordering operation that occurred in the container associated with this drop destination modifier.
- [`reorderDestination(for:itemID:in:)`](dropsession/reorderdestination(for_itemid_in_)~302051.md) — Provides the destination value of a reordering operation that occurred in the container associated with this drop destination modifier.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Identifiable`](../swift/identifiable.md) — A class of types whose instances hold the value of an entity with stable identity.

## See Also

### Moving items

- [`DragSession`](dragsession.md) — Describes the ongoing dragging session.
