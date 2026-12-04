---
title: "sourceFrame(byTrackID:)"
path: /documentation/avfoundation/avasynchronousvideocompositionrequest/sourceframe(bytrackid:)
url: https://developer.apple.com/documentation/avfoundation/avasynchronousvideocompositionrequest/sourceframe(bytrackid:)
kind: method
module: AVFoundation
platforms: "iOS 7.0+ (deprecated 27.0), iPadOS 7.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.9+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# sourceFrame(byTrackID:)

*Instance Method*

Returns a source pixel buffer for the track that contains the specified identifier.

**Availability:** iOS 7.0+ (deprecated 27.0), iPadOS 7.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.9+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
func sourceFrame(byTrackID trackID: CMPersistentTrackID) -> CVPixelBuffer?
```

## Parameters

- `trackID`: The identifier of the track that contains the source frame.

## Return Value

A pixel buffer, or `nil` if not found.

## See Also

### Accessing source data

- [`attach(_:to:)`](attach(__to_)~1d38df.md) — Associates the pixel buffer with the specified spatial configuration.
- [`sourceReadOnlyPixelBuffer(byTrackID:)`](sourcereadonlypixelbuffer(bytrackid_)~12cc34.md) — Returns the source CVReadOnlyPixelBuffer for the given track ID. If the track contains tagged buffers, a pixel buffer from one of the tagged buffers will be returned.
- [`sourceReadySampleBuffer(byTrackID:)`](sourcereadysamplebuffer(bytrackid_)~fffb4e.md) — Returns the source CMReadySampleBuffer for the given track ID.
- [`sourceSampleBuffer(byTrackID:)`](sourcesamplebuffer(bytrackid_)~a8642d.md) — Returns a source sample buffer for the track that contains the specified identifier. *(deprecated)*
- [`sourceSampleDataTrackIDs`](sourcesampledatatrackids-3yiab.md) — The identifiers of tracks that contain source sample data.
- [`sourceTaggedDynamicBuffers(byTrackID:)`](sourcetaggeddynamicbuffers(bytrackid_)~2ff14d.md) — Returns the source tagged dynamic buffers for the given track ID. Returns nil if the video track does not contain tagged buffers, or if the track does not contain video. This function should only be called when supportsSourceTaggedBuffer...
- [`sourceTimedMetadata(byTrackID:)`](sourcetimedmetadata(bytrackid_)~d28c22.md) — Returns a source timed metadata group for the track that contains the specified identifier.
- [`sourceTrackIDs`](sourcetrackids.md) — The identifiers of tracks that contain source video.
