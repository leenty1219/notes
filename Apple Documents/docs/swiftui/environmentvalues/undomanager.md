---
title: "undoManager"
path: /documentation/swiftui/environmentvalues/undomanager
url: https://developer.apple.com/documentation/swiftui/environmentvalues/undomanager
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# undoManager

*Instance Property*

The undo manager used to register a view’s undo operations.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var undoManager: UndoManager? { get }
```

## Discussion

This value is `nil` when the environment represents a context that doesn’t support undo and redo operations. You can skip registration of an undo operation when this value is `nil`.

## See Also

### Accessing document configuration

- [`documentConfiguration`](documentconfiguration.md) — The configuration of a document in a [`DocumentGroup`](../documentgroup.md).
- [`DocumentConfiguration`](../documentconfiguration.md) — The configuration of a document in a [`DocumentGroup`](../documentgroup.md).
