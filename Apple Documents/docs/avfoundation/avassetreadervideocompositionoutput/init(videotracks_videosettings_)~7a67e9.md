---
title: "init(videoTracks:videoSettings:)"
path: /documentation/avfoundation/avassetreadervideocompositionoutput/init(videotracks:videosettings:)
url: https://developer.apple.com/documentation/avfoundation/avassetreadervideocompositionoutput/init(videotracks:videosettings:)
kind: init
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# init(videoTracks:videoSettings:)

*Initializer*

Creates an object that reads composited video frames from the specified video tracks.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
init(videoTracks: [AVAssetTrack], videoSettings: [String : Any]?)
```

## Parameters

- `videoTracks`: An array of asset tracks from which to read video frames for compositing. The media type of each track must be [`video`](../avmediatype/video.md).
- `videoSettings`: Specifying a `nil` value configures the output to return samples in an uncompressed format.
