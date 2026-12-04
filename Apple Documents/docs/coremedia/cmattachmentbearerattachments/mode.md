---
title: "CMAttachmentBearerAttachments.Mode"
path: /documentation/coremedia/cmattachmentbearerattachments/mode
url: https://developer.apple.com/documentation/coremedia/cmattachmentbearerattachments/mode
kind: enum
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMAttachmentBearerAttachments.Mode

*Enumeration*

An enumeration that defines the available attachment modes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum Mode
```

## Topics

### Cases

- [`CMAttachmentBearerAttachments.Mode.shouldPropagate`](mode/shouldpropagate.md) — A mode that propagates attachments.
- [`CMAttachmentBearerAttachments.Mode.shouldNotPropagate`](mode/shouldnotpropagate.md) — A mode that doesn’t propagate attachments.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managing Attachments

- [`merge(_:mode:)`](merge(__mode_)~caa5ee.md) — Sets a collection of attachments on the object.
- [`removeAll()`](removeall().md) — Removes all attachments from this object.
