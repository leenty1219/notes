---
title: "DocumentConfiguration"
path: /documentation/swiftui/documentconfiguration
url: https://developer.apple.com/documentation/swiftui/documentconfiguration
kind: struct
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# DocumentConfiguration

*Structure*

The configuration of a document in a [`DocumentGroup`](documentgroup.md).

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
struct DocumentConfiguration
```

## Topics

### Getting configuration values

- [`fileURL`](documentconfiguration/fileurl.md) — A URL of an open document.
- [`isEditable`](documentconfiguration/iseditable.md) — A Boolean value that indicates whether you can edit the document.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing document configuration

- [`documentConfiguration`](environmentvalues/documentconfiguration.md) — The configuration of a document in a [`DocumentGroup`](documentgroup.md).
- [`undoManager`](environmentvalues/undomanager.md) — The undo manager used to register a view’s undo operations.
