---
title: "AVAsynchronousVideoCompositionRequest"
path: /documentation/avfoundation/avasynchronousvideocompositionrequest
url: https://developer.apple.com/documentation/avfoundation/avasynchronousvideocompositionrequest
kind: class
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# AVAsynchronousVideoCompositionRequest

*Class*

An object that contains information a video compositor needs to render an output pixel buffer.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAsynchronousVideoCompositionRequest
```

## Overview

The video compositor must adopt the [`AVVideoCompositing`](avvideocompositing.md) protocol.

## Topics

### Inspecting the request

- [`compositionTime`](avasynchronousvideocompositionrequest/compositiontime.md) — A time for which to compose the frame.
- [`renderContext`](avasynchronousvideocompositionrequest/rendercontext.md) — The rendering context of the video composition.
- [`videoCompositionInstruction`](avasynchronousvideocompositionrequest/videocompositioninstruction.md) — A video composition instruction that indicates how to compose the frame.

### Accessing source data

- [`attach(_:to:)`](avasynchronousvideocompositionrequest/attach(__to_)~1d38df.md) — Associates the pixel buffer with the specified spatial configuration.
- [`sourceFrame(byTrackID:)`](avasynchronousvideocompositionrequest/sourceframe(bytrackid_)~6ecab8.md) — Returns a source pixel buffer for the track that contains the specified identifier. *(deprecated)*
- [`sourceReadOnlyPixelBuffer(byTrackID:)`](avasynchronousvideocompositionrequest/sourcereadonlypixelbuffer(bytrackid_)~12cc34.md) — Returns the source CVReadOnlyPixelBuffer for the given track ID. If the track contains tagged buffers, a pixel buffer from one of the tagged buffers will be returned.
- [`sourceReadySampleBuffer(byTrackID:)`](avasynchronousvideocompositionrequest/sourcereadysamplebuffer(bytrackid_)~fffb4e.md) — Returns the source CMReadySampleBuffer for the given track ID.
- [`sourceSampleBuffer(byTrackID:)`](avasynchronousvideocompositionrequest/sourcesamplebuffer(bytrackid_)~a8642d.md) — Returns a source sample buffer for the track that contains the specified identifier. *(deprecated)*
- [`sourceSampleDataTrackIDs`](avasynchronousvideocompositionrequest/sourcesampledatatrackids-3yiab.md) — The identifiers of tracks that contain source sample data.
- [`sourceTaggedDynamicBuffers(byTrackID:)`](avasynchronousvideocompositionrequest/sourcetaggeddynamicbuffers(bytrackid_)~2ff14d.md) — Returns the source tagged dynamic buffers for the given track ID. Returns nil if the video track does not contain tagged buffers, or if the track does not contain video. This function should only be called when supportsSourceTaggedBuffer...
- [`sourceTimedMetadata(byTrackID:)`](avasynchronousvideocompositionrequest/sourcetimedmetadata(bytrackid_)~d28c22.md) — Returns a source timed metadata group for the track that contains the specified identifier.
- [`sourceTrackIDs`](avasynchronousvideocompositionrequest/sourcetrackids.md) — The identifiers of tracks that contain source video.

### Finishing the request

- [`finish(withComposedVideoFrame:)`](avasynchronousvideocompositionrequest/finish(withcomposedvideoframe_)~ea72de.md) — Finishes the request to compose the frame. *(deprecated)*
- [`finish(withComposedPixelBuffer:)`](avasynchronousvideocompositionrequest/finish(withcomposedpixelbuffer_)~c9e241.md) — The method that the custom compositor calls when composition succeeds.
- [`finish(withComposedTaggedBuffers:)`](avasynchronousvideocompositionrequest/finish(withcomposedtaggedbuffers_)~eef6f6.md) — The method that the custom compositor calls when composition succeeds.
- [`finish(with:)`](avasynchronousvideocompositionrequest/finish(with_)~278a92.md) — Finishes the request with an error.
- [`finishCancelledRequest()`](avasynchronousvideocompositionrequest/finishcancelledrequest().md) — Cancels the request to compose a video frame.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Rendering the composition

- [`startRequest(_:)`](avvideocompositing/startrequest(__)~b4772c.md) — Directs a custom video compositor object to create a new pixel buffer composed asynchronously from a collection of sources.
- [`cancelAllPendingVideoCompositionRequests()`](avvideocompositing/cancelallpendingvideocompositionrequests().md) — Directs a custom video compositor object to cancel or finish all pending video composition requests.
