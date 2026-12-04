---
title: "init(unsafeMarkerOnlySampleBuffer:)"
path: /documentation/coremedia/cmreadysamplebuffer/init(unsafemarkeronlysamplebuffer:)
url: https://developer.apple.com/documentation/coremedia/cmreadysamplebuffer/init(unsafemarkeronlysamplebuffer:)
kind: init
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(unsafeMarkerOnlySampleBuffer:)

*Initializer*

Create a ready sample buffer with marker content from an existing sample buffer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init(unsafeMarkerOnlySampleBuffer unsafeBuffer: sending CMSampleBuffer)
```

## Discussion

Marker sample buffers have no content and no format description.
