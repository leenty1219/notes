---
title: "sourceTrackIDForFrameTiming"
path: /documentation/avfoundation/avmutablevideocomposition/sourcetrackidforframetiming
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocomposition/sourcetrackidforframetiming
kind: property
module: AVFoundation
platforms: "iOS 11.0+ (deprecated 26.0), iPadOS 11.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.13+ (deprecated 26.0), tvOS 11.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)"
---

# sourceTrackIDForFrameTiming

*Instance Property*

An identifier of the source track from which the video composition derives frame timing.

**Availability:** iOS 11.0+ (deprecated 26.0), iPadOS 11.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.13+ (deprecated 26.0), tvOS 11.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)

```swift
var sourceTrackIDForFrameTiming: CMPersistentTrackID { get set }
```

## Discussion

If an empty edit is encountered in the source asset’s track, the compositor composes frames as needed up to the frequency specified in [`frameDuration`](../avvideocomposition/frameduration.md) property. Otherwise the frame timing for the video composition is derived from the source asset’s track with the corresponding ID.

## See Also

### Identifying source tracks

- [`sourceSampleDataTrackIDs`](sourcesampledatatrackids-7i02t.md) — The identifiers of source sample data tracks in the composition that the object requires to compose frames.
