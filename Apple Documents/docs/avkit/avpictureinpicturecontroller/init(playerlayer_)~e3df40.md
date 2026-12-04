---
title: "init(playerLayer:)"
path: /documentation/avkit/avpictureinpicturecontroller/init(playerlayer:)
url: https://developer.apple.com/documentation/avkit/avpictureinpicturecontroller/init(playerlayer:)
kind: init
module: AVKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# init(playerLayer:)

*Initializer*

Creates a Picture in Picture controller with a player layer.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
convenience init?(playerLayer: AVPlayerLayer)
```

## Parameters

- `playerLayer`: The player layer from which to source the media content for the Picture in Picture controller.

## Discussion

For Picture in Picture to work correctly, maintain a strong reference to this object whether your app is running in the foreground or background.

> **Important**
>
>  Before attempting to create a controller instance, verify that the current device supports Picture in Picture by calling the [`isPictureInPictureSupported()`](ispictureinpicturesupported().md) class method. Attempting to create a Picture in Picture controller on an unsupported device returns `nil`.

## See Also

### Creating a controller

- [`init(contentSource:)`](init(contentsource_)~cfb0e2.md) — Creates a Picture in Picture controller with a content source.
