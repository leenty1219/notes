---
title: "droppedFrameReason"
path: /documentation/coremedia/cmsamplebufferattachmentkeydefinitions/droppedframereason
url: https://developer.apple.com/documentation/coremedia/cmsamplebufferattachmentkeydefinitions/droppedframereason
kind: property
module: Core Media
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# droppedFrameReason

*Type Property*

Indicates the reason the current video frame was dropped.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
static let droppedFrameReason: CVAttachmentKeyDefinition<CMSampleBufferAttachmentKeyDefinitions.ShouldPropagate, CMDroppedFrameReason>
```

## Discussion

Sample buffers with this attachment contain no image or data buffer. They mark a dropped video frame. This attachment identifies the reason the frame was dropped.
