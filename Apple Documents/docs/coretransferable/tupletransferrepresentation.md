---
title: "TupleTransferRepresentation"
path: /documentation/coretransferable/tupletransferrepresentation
url: https://developer.apple.com/documentation/coretransferable/tupletransferrepresentation
kind: struct
module: Core Transferable
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# TupleTransferRepresentation

*Structure*

A wrapper type for tuples that contain transfer representations.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct TupleTransferRepresentation<Item, Value> where Item : Transferable, Value : Sendable
```

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`TransferRepresentation`](transferrepresentation.md) — A declarative description of the process of importing and exporting a transferable item.

## See Also

### Supporting types

- [`TransferRepresentationBuilder`](transferrepresentationbuilder.md) — Creates a transfer representation by composing existing transfer representations.
