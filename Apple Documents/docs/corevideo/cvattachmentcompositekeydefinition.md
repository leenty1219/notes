---
title: "CVAttachmentCompositeKeyDefinition"
path: /documentation/corevideo/cvattachmentcompositekeydefinition
url: https://developer.apple.com/documentation/corevideo/cvattachmentcompositekeydefinition
kind: struct
module: Core Video
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CVAttachmentCompositeKeyDefinition

*Structure*

Associates a set of raw attachment keys with a value type and preferred propagation mode.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct CVAttachmentCompositeKeyDefinition<ModePreference, Value> where ModePreference : CVAttachmentModePreference, Value : CVAttachmentValueRepresentable
```

## Overview

The rawValues array should contain raw key strings required to represent any instance of Value. Even if some of the elements in rawValues are not required to represent certain instances of Value.

## Topics

### Initializers

- [`init(_:)`](cvattachmentcompositekeydefinition/init(__)~00a2b9.md)

### Instance Properties

- [`rawValues`](cvattachmentcompositekeydefinition/rawvalues.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Attachment system (Swift)

- [`CVAttachmentAccess`](cvattachmentaccess.md) — Provides access to the attachments of a buffer.
- [`CVAttachmentContainer`](cvattachmentcontainer.md) — Provides storage for buffer attachments independent of the buffer lifetime
- [`CVAttachmentRawValue`](cvattachmentrawvalue.md) — A lightweight wrapper around raw attachment values.
- [`CVAttachmentKeyDefinition`](cvattachmentkeydefinition.md) — Associates a raw attachment key with a value type and preferred propagation mode.
- [`CVAttachmentKeyDefinitionWithDefault`](cvattachmentkeydefinitionwithdefault.md) — Associates a raw attachment key with a default value and preferred propagation mode.
- [`CVAttachmentModePreferenceShouldPropagate`](cvattachmentmodepreferenceshouldpropagate.md) — Sets preferred mode for attachment to should propagate
- [`CVAttachmentModePreferenceShouldNotPropagate`](cvattachmentmodepreferenceshouldnotpropagate.md) — Sets preferred mode for attachment to should not propagate
