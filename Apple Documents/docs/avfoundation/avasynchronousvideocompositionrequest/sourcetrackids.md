---
title: "sourceTrackIDs"
path: /documentation/avfoundation/avasynchronousvideocompositionrequest/sourcetrackids
url: https://developer.apple.com/documentation/avfoundation/avasynchronousvideocompositionrequest/sourcetrackids
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# sourceTrackIDs

*Instance Property*

The identifiers of tracks that contain source video.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var sourceTrackIDs: [NSNumber] { get }
```

## See Also

### Accessing source data

- [`attach(_:to:)`](attach(__to_)~1d38df.md) — Associates the pixel buffer with the specified spatial configuration.
- [`sourceFrame(byTrackID:)`](sourceframe(bytrackid_)~6ecab8.md) — Returns a source pixel buffer for the track that contains the specified identifier. *(deprecated)*
- [`sourceReadOnlyPixelBuffer(byTrackID:)`](sourcereadonlypixelbuffer(bytrackid_)~12cc34.md) — Returns the source CVReadOnlyPixelBuffer for the given track ID. If the track contains tagged buffers, a pixel buffer from one of the tagged buffers will be returned.
- [`sourceReadySampleBuffer(byTrackID:)`](sourcereadysamplebuffer(bytrackid_)~fffb4e.md) — Returns the source CMReadySampleBuffer for the given track ID.
- [`sourceSampleBuffer(byTrackID:)`](sourcesamplebuffer(bytrackid_)~a8642d.md) — Returns a source sample buffer for the track that contains the specified identifier. *(deprecated)*
- [`sourceSampleDataTrackIDs`](sourcesampledatatrackids-3yiab.md) — The identifiers of tracks that contain source sample data.
- [`sourceTaggedDynamicBuffers(byTrackID:)`](sourcetaggeddynamicbuffers(bytrackid_)~2ff14d.md) — Returns the source tagged dynamic buffers for the given track ID. Returns nil if the video track does not contain tagged buffers, or if the track does not contain video. This function should only be called when supportsSourceTaggedBuffer...
- [`sourceTimedMetadata(byTrackID:)`](sourcetimedmetadata(bytrackid_)~d28c22.md) — Returns a source timed metadata group for the track that contains the specified identifier.
