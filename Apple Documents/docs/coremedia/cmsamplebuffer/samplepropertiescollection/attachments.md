---
title: "attachments"
path: /documentation/coremedia/cmsamplebuffer/samplepropertiescollection/attachments
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/samplepropertiescollection/attachments
kind: property
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# attachments

*Instance Property*

Access sample attachments.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var attachments: [CMSampleBuffer.SampleAttachments]? { get set }
```

## Discussion

When setting attachments array, the number of entries must match [`count`](count.md).
