---
title: "interleavedWithMainMediaData"
path: /documentation/avfoundation/avassetwriterinput/mediadatalocation-swift.struct/interleavedwithmainmediadata
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/mediadatalocation-swift.struct/interleavedwithmainmediadata
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# interleavedWithMainMediaData

*Type Property*

A value that indicates to interleave the input’s media data with other media data.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
static let interleavedWithMainMediaData: AVAssetWriterInput.MediaDataLocation
```

## See Also

### Media data locations

- [`beforeMainMediaDataNotInterleaved`](beforemainmediadatanotinterleaved.md) — A value that indicates to use noninterleaved data, and write it before interleaved data.
- [`sparselyInterleavedWithMainMediaData`](sparselyinterleavedwithmainmediadata.md) — Indicates that there may be large segments of time without any media data from this track. When mediaDataLocation is set to this value, AVAssetWriter will interleave the media data, but will not wait for media data from this track to ach...
