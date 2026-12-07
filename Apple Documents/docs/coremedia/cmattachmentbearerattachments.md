---
title: "CMAttachmentBearerAttachments"
path: /documentation/coremedia/cmattachmentbearerattachments
url: https://developer.apple.com/documentation/coremedia/cmattachmentbearerattachments
kind: struct
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMAttachmentBearerAttachments

*Structure*

A structure that contains attachments.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct CMAttachmentBearerAttachments
```

## Topics

### Inspecting Attachments

- [`propagated`](cmattachmentbearerattachments/propagated.md) — A dictionary of attachments to copy when propagating attachments from one object to another.
- [`nonPropagated`](cmattachmentbearerattachments/nonpropagated.md) — A dictionary of attachments to not copy when propagating attachments from one object to another.

### Accessing Attachments

- [`subscript(_:)`](cmattachmentbearerattachments/subscript(__)-8uau0~49459d.md) — Gets the value associated with the specified attachment.
- [`subscript(_:)`](cmattachmentbearerattachments/subscript(__)-74jgw~c13412.md) — Gets the value associated with the specified attachment key.
- [`CMAttachmentBearerAttachments.Value`](cmattachmentbearerattachments/value.md) — An enumeration of attachment values.

### Managing Attachments

- [`merge(_:mode:)`](cmattachmentbearerattachments/merge(__mode_)~caa5ee.md) — Sets a collection of attachments on the object.
- [`CMAttachmentBearerAttachments.Mode`](cmattachmentbearerattachments/mode.md) — An enumeration that defines the available attachment modes.
- [`removeAll()`](cmattachmentbearerattachments/removeall().md) — Removes all attachments from this object.

## See Also

### Processing Attachments

- [`attachments`](cmattachmentbearerprotocol/attachments.md) — All attachments for this object.
- [`propagateAttachments(to:)`](cmattachmentbearerprotocol/propagateattachments(to_)~6e81d7.md) — Copies all propagable attachments from one attachment bearer object to another.
