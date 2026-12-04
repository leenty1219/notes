---
title: "hevcTemporalInfo"
path: /documentation/coremedia/cmsamplebuffer/sampleattachments-swift.struct/hevctemporalinfo
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/sampleattachments-swift.struct/hevctemporalinfo
kind: property
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# hevcTemporalInfo

*Instance Property*

Indicates a video frame’s level within a hierarchical frame dependency structure.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var hevcTemporalInfo: CMSampleBuffer.HEVCTemporalInfo? { get set }
```

## Discussion

When present, the temporal level attachments among a group of video frames provide information about where inter-frame dependencies may and may not exist.

This attachment is read from and written to media files.
