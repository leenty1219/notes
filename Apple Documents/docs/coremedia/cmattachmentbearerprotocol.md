---
title: "CMAttachmentBearerProtocol"
path: /documentation/coremedia/cmattachmentbearerprotocol
url: https://developer.apple.com/documentation/coremedia/cmattachmentbearerprotocol
kind: protocol
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMAttachmentBearerProtocol

*Protocol*

A protocol for objects that can carry attachments.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
protocol CMAttachmentBearerProtocol
```

## Topics

### Processing Attachments

- [`attachments`](cmattachmentbearerprotocol/attachments.md) — All attachments for this object.
- [`propagateAttachments(to:)`](cmattachmentbearerprotocol/propagateattachments(to_)~6e81d7.md) — Copies all propagable attachments from one attachment bearer object to another.
- [`CMAttachmentBearerAttachments`](cmattachmentbearerattachments.md) — A structure that contains attachments.

## Relationships

### Conforming Types

- [`CMBlockBuffer`](cmblockbuffer.md) — A reference to a block buffer instance.
- [`CMSampleBuffer`](cmsamplebuffer.md) — A reference to a buffer of media data.

## See Also

### Data Types

- [`CMAttachmentBearer`](cmattachmentbearer.md) — An object that can carry attachments.
- [`CMAttachmentMode`](cmattachmentmode.md) — The mode to use when propagating attachments.
