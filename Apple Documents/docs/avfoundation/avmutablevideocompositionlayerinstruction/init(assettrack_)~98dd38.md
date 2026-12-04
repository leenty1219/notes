---
title: "init(assetTrack:)"
path: /documentation/avfoundation/avmutablevideocompositionlayerinstruction/init(assettrack:)
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocompositionlayerinstruction/init(assettrack:)
kind: init
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)"
---

# init(assetTrack:)

*Initializer*

Creates a new mutable video composition layer instruction for the given track.

**Availability:** iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)

```swift
convenience init(assetTrack track: AVAssetTrack)
```

## Parameters

- `track`: The asset track to which to apply the instruction.

## Return Value

A new mutable video composition layer instruction with no transform or opacity ramps and [`trackID`](trackid.md) initialized to the track ID of `track`.
