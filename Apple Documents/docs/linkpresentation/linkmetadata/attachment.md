---
title: "LinkMetadata.Attachment"
path: /documentation/linkpresentation/linkmetadata/attachment
url: https://developer.apple.com/documentation/linkpresentation/linkmetadata/attachment
kind: struct
module: Link Presentation
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+"
---

# LinkMetadata.Attachment

*Structure*

Describes a kind of attachment to the metadata.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+

```swift
nonisolated struct Attachment
```

## Topics

### Type Properties

- [`icon`](attachment/icon.md) — The descriptor for an icon attachment. The corresponding media type must support the content type of the metadata’s icon data.
- [`image`](attachment/image.md) — The descriptor for an image attachment. The corresponding media type must support the content type of the metadata’s image data.
- [`video`](attachment/video.md) — The descriptor for a local video attachment. The corresponding media type must support the content type of the metadata’s local video data.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
