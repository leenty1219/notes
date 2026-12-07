---
title: "presentationTimeStamp"
path: /documentation/avfoundation/avassetsegmentreportsampleinformation/presentationtimestamp
url: https://developer.apple.com/documentation/avfoundation/avassetsegmentreportsampleinformation/presentationtimestamp
kind: property
module: AVFoundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# presentationTimeStamp

*Instance Property*

The presentation timestamp (PTS) of a sample.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
var presentationTimeStamp: CMTime { get }
```

## Discussion

This timestamp may be different from the [`earliestPresentationTimeStamp`](../avassetsegmenttrackreport/earliestpresentationtimestamp.md) if the video’s author encodes it using frame reordering.

## See Also

### Inspecting the information

- [`offset`](offset.md) — The offset of a sample in the segment.
- [`length`](length.md) — The length of the sample data.
- [`isSyncSample`](issyncsample.md) — A Boolean value that indicates whether the sample is a key frame.
