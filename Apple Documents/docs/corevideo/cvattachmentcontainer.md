---
title: "CVAttachmentContainer"
path: /documentation/corevideo/cvattachmentcontainer
url: https://developer.apple.com/documentation/corevideo/cvattachmentcontainer
kind: struct
module: Core Video
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CVAttachmentContainer

*Structure*

Provides storage for buffer attachments independent of the buffer lifetime

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
@dynamicMemberLookup struct CVAttachmentContainer<Keys> where Keys : CVAttachmentKeyDefinitions
```

## Overview

This object can be used to hold a copy of all buffer attachments. The attachment values can be accessed as properties of this object similar to [`CVAttachmentAccess`](cvattachmentaccess.md).

## Topics

### Initializers

- [`init(propagated:nonPropagated:)`](cvattachmentcontainer/init(propagated_nonpropagated_)~6c7c33.md)

### Instance Methods

- [`attachedMode(of:)`](cvattachmentcontainer/attachedmode(of_)-4qvrl~dc022e.md) — Returns the propagation mode of a stored attachment you identify with a key path to a key definition, without retrieving the value.
- [`attachedMode(of:)`](cvattachmentcontainer/attachedmode(of_)-7vger~71f6f8.md) — Returns the propagation mode of a stored attachment you identify with a key path to a key definition that supplies a default, without retrieving it.
- [`attachedMode(of:)`](cvattachmentcontainer/attachedmode(of_)-p6ms~81c222.md) — Returns the propagation mode of a stored attachment you identify by its raw key string, without retrieving the value.
- [`removeAll()`](cvattachmentcontainer/removeall().md) — Removes all attachments.
- [`update(from:)`](cvattachmentcontainer/update(from_)~a60ac6.md) — Updates propagated and non-propagated attachment values using the provided container.

### Subscripts

- [`subscript(_:as:)`](cvattachmentcontainer/subscript(__as_)~7d8605.md) — Get or set attachment value associated with a string key
- [`subscript(dynamicMember:)`](cvattachmentcontainer/subscript(dynamicmember_)-3qlmo~b84481.md) — Get or set attachment value as a property of this object.
- [`subscript(dynamicMember:)`](cvattachmentcontainer/subscript(dynamicmember_)-8zxr1~21ae72.md) — Get or set attachment value as a property of this object with default value.
- [`subscript(dynamicMember:)`](cvattachmentcontainer/subscript(dynamicmember_)-fjtq~ed3c28.md) — Get or set composite attachment value as a property of this object.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Attachment system (Swift)

- [`CVAttachmentAccess`](cvattachmentaccess.md) — Provides access to the attachments of a buffer.
- [`CVAttachmentRawValue`](cvattachmentrawvalue.md) — A lightweight wrapper around raw attachment values.
- [`CVAttachmentKeyDefinition`](cvattachmentkeydefinition.md) — Associates a raw attachment key with a value type and preferred propagation mode.
- [`CVAttachmentKeyDefinitionWithDefault`](cvattachmentkeydefinitionwithdefault.md) — Associates a raw attachment key with a default value and preferred propagation mode.
- [`CVAttachmentCompositeKeyDefinition`](cvattachmentcompositekeydefinition.md) — Associates a set of raw attachment keys with a value type and preferred propagation mode.
- [`CVAttachmentModePreferenceShouldPropagate`](cvattachmentmodepreferenceshouldpropagate.md) — Sets preferred mode for attachment to should propagate
- [`CVAttachmentModePreferenceShouldNotPropagate`](cvattachmentmodepreferenceshouldnotpropagate.md) — Sets preferred mode for attachment to should not propagate
