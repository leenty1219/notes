---
title: "trimDurationAtStart"
path: /documentation/coremedia/cmsamplebufferattachmentkeydefinitions/trimdurationatstart
url: https://developer.apple.com/documentation/coremedia/cmsamplebufferattachmentkeydefinitions/trimdurationatstart
kind: property
module: Core Media
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# trimDurationAtStart

*Type Property*

The duration that should be removed at the beginning of the sample buffer, after decoding.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
static let trimDurationAtStart: CVAttachmentKeyDefinitionWithDefault<CMSampleBufferAttachmentKeyDefinitions.ShouldPropagate, CMTime>
```

## Discussion

The getter returns the default value of [`zero`](../cmtime/zero.md) (nothing removed) if this attachment is not present. In cases where all the output after decoding the sample buffer is to be discarded (for example, the samples are only being decoded to prime the decoder) the usual convention is to set [`trimDurationAtStart`](trimdurationatstart.md) to the whole duration and not to set a [`trimDurationAtEnd`](trimdurationatend.md) attachment.
