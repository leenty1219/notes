---
title: "isShutterSoundSuppressionEnabled"
path: /documentation/avfoundation/avcapturephotosettings/isshuttersoundsuppressionenabled
url: https://developer.apple.com/documentation/avfoundation/avcapturephotosettings/isshuttersoundsuppressionenabled
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# isShutterSoundSuppressionEnabled

*Instance Property*

A Boolean value that indicates whether to suppress the built-in shutter sound when capturing a photo.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
var isShutterSoundSuppressionEnabled: Bool { get set }
```

## Discussion

The default value is [`false`](../../swift/false.md). Set the value to [`true`](../../swift/true.md) to suppress the photo output’s built-in shutter sound for this request. The photo output throws an invalid argument exception when calling [`capturePhoto(with:delegate:)`](../avcapturephotooutput/capturephoto(with_delegate_)~bcf59a.md) if its [`isShutterSoundSuppressionSupported`](../avcapturephotooutput/isshuttersoundsuppressionsupported.md) property returns [`false`](../../swift/false.md).
