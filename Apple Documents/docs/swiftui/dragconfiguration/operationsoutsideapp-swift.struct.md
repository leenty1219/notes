---
title: "DragConfiguration.OperationsOutsideApp"
path: /documentation/swiftui/dragconfiguration/operationsoutsideapp-swift.struct
url: https://developer.apple.com/documentation/swiftui/dragconfiguration/operationsoutsideapp-swift.struct
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# DragConfiguration.OperationsOutsideApp

*Structure*

Describes the suggested drag operations to other applications.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct OperationsOutsideApp
```

## Overview

To create a default configuration, initialize it without parameters.

On iOS, the default behavior is to disallow drag outside the application. On macOS—support drag-to-copy to destinations both within the application and to other apps.

In addition to `copy`, add `move` operation support by specifying that in the initializer:

```swift
struct DraggableBookView: View {
    var id: UUID

    var body: some View {
        BookView()
            .draggable(Book(id: id))
            .dragConfiguration(makeConfiguration())
    }

    func makeConfiguration() -> DragConfiguration {
        let operations = OperationsOutsideApp(
            allowCopy: true, allowMove: true
        )
        return DragConfiguration(operationsOutsideApp: operations)
    }
}
```

In the example above, an application provides operations that will be suggested to other applications. Drags to destinations within the app will use the default behavior: suggest operation `copy` to drag destinations.

## Topics

### Initializers

- [`init(allowCopy:)`](operationsoutsideapp-swift.struct/init(allowcopy_)~a17cae.md) — Creates a value that describes the operations allowed for drags to other applications.
- [`init(allowCopy:allowMove:allowDelete:)`](operationsoutsideapp-swift.struct/init(allowcopy_allowmove_allowdelete_)~2cbc07.md) — Creates a value that describes the operations allowed for drags to other applications.

### Instance Properties

- [`allowAlias`](operationsoutsideapp-swift.struct/allowalias.md) — A Boolean value indicating if the drag operation supports creating aliases to the dropped items.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
