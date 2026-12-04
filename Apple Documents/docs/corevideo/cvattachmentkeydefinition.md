---
title: "CVAttachmentKeyDefinition"
path: /documentation/corevideo/cvattachmentkeydefinition
url: https://developer.apple.com/documentation/corevideo/cvattachmentkeydefinition
kind: struct
module: Core Video
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CVAttachmentKeyDefinition

*Structure*

Associates a raw attachment key with a value type and preferred propagation mode.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct CVAttachmentKeyDefinition<ModePreference, Value> where ModePreference : CVAttachmentModePreference, Value : CVAttachmentValueRepresentable
```

## Topics

### Initializers

- [`init(_:)`](cvattachmentkeydefinition/init(__)~00a2b9.md)

### Instance Properties

- [`rawValue`](cvattachmentkeydefinition/rawvalue.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByExtendedGraphemeClusterLiteral`](../swift/expressiblebyextendedgraphemeclusterliteral.md) — A type that can be initialized with a string literal containing a single extended grapheme cluster.
- [`ExpressibleByStringLiteral`](../swift/expressiblebystringliteral.md) — A type that can be initialized with a string literal.
- [`ExpressibleByUnicodeScalarLiteral`](../swift/expressiblebyunicodescalarliteral.md) — A type that can be initialized with a string literal containing a single Unicode scalar value.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Attachment system (Swift)

- [`CVAttachmentAccess`](cvattachmentaccess.md) — Provides access to the attachments of a buffer.
- [`CVAttachmentContainer`](cvattachmentcontainer.md) — Provides storage for buffer attachments independent of the buffer lifetime
- [`CVAttachmentRawValue`](cvattachmentrawvalue.md) — A lightweight wrapper around raw attachment values.
- [`CVAttachmentKeyDefinitionWithDefault`](cvattachmentkeydefinitionwithdefault.md) — Associates a raw attachment key with a default value and preferred propagation mode.
- [`CVAttachmentCompositeKeyDefinition`](cvattachmentcompositekeydefinition.md) — Associates a set of raw attachment keys with a value type and preferred propagation mode.
- [`CVAttachmentModePreferenceShouldPropagate`](cvattachmentmodepreferenceshouldpropagate.md) — Sets preferred mode for attachment to should propagate
- [`CVAttachmentModePreferenceShouldNotPropagate`](cvattachmentmodepreferenceshouldnotpropagate.md) — Sets preferred mode for attachment to should not propagate
