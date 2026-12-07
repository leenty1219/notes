---
title: "init(sampleBufferDisplayLayer:playbackDelegate:)"
path: /documentation/avkit/avpictureinpicturecontroller/contentsource-swift.class/init(samplebufferdisplaylayer:playbackdelegate:)
url: https://developer.apple.com/documentation/avkit/avpictureinpicturecontroller/contentsource-swift.class/init(samplebufferdisplaylayer:playbackdelegate:)
kind: init
module: AVKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# init(sampleBufferDisplayLayer:playbackDelegate:)

*Initializer*

Creates a content source with a sample buffer display layer.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
init(sampleBufferDisplayLayer: AVSampleBufferDisplayLayer, playbackDelegate: any AVPictureInPictureSampleBufferPlaybackDelegate)
```

## Parameters

- `sampleBufferDisplayLayer`: The sample buffer display layer to show in Picture in Picture.
- `playbackDelegate`: The playback delegate object that responds to Picture in Picture events.

## See Also

### Creating a content source

- [`init(playerLayer:)`](init(playerlayer_)~e3df40.md) — Creates a content source with a player layer.
- [`init(activeVideoCallSourceView:contentViewController:)`](init(activevideocallsourceview_contentviewcontroller_)~8f99cf.md) — Creates a content source with an active video call.
