---
title: "CMAttachmentMode"
path: /documentation/coremedia/cmattachmentmode
url: https://developer.apple.com/documentation/coremedia/cmattachmentmode
kind: typealias
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMAttachmentMode

*Type Alias*

The mode to use when propagating attachments.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias CMAttachmentMode = UInt32
```

## Discussion

Set these attributes when adding attachments to a [`CMAttachmentBearer`](cmattachmentbearer.md) object.

## Topics

### Modes

- [`kCMAttachmentMode_ShouldNotPropagate`](kcmattachmentmode_shouldnotpropagate.md) — A mode that doesn’t propagate attachments to another object.
- [`kCMAttachmentMode_ShouldPropagate`](kcmattachmentmode_shouldpropagate.md) — A mode that propagates attachments to another object.

## See Also

### Data Types

- [`CMAttachmentBearerProtocol`](cmattachmentbearerprotocol.md) — A protocol for objects that can carry attachments.
- [`CMAttachmentBearer`](cmattachmentbearer.md) — An object that can carry attachments.
