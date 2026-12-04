---
title: "CVAttachmentMode"
path: /documentation/corevideo/cvattachmentmode
url: https://developer.apple.com/documentation/corevideo/cvattachmentmode
kind: enum
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CVAttachmentMode

*Enumeration*

The propagation modes of a Core Video buffer attachment.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum CVAttachmentMode
```

## Overview

You set these attributes when adding attachments to a [`CVBuffer`](cvbuffer.md) object.

## Topics

### Constants

- [`CVAttachmentMode.shouldNotPropagate`](cvattachmentmode/shouldnotpropagate.md) — Indicates to not propagate the attachment.
- [`CVAttachmentMode.shouldPropagate`](cvattachmentmode/shouldpropagate.md) — Indicates to copy the attachment.

### Initializers

- [`init(rawValue:)`](cvattachmentmode/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data types

- [`CVBuffer`](cvbuffer.md)
