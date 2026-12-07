---
title: "photoOutput(_:didFinishCaptureFor:error:)"
path: /documentation/avfoundation/avcapturephotocapturedelegate/photooutput(_:didfinishcapturefor:error:)
url: https://developer.apple.com/documentation/avfoundation/avcapturephotocapturedelegate/photooutput(_:didfinishcapturefor:error:)
kind: method
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# photoOutput(_:didFinishCaptureFor:error:)

*Instance Method*

Notifies the delegate that the capture process is complete.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
optional func photoOutput(_ output: AVCapturePhotoOutput, didFinishCaptureFor resolvedSettings: AVCaptureResolvedPhotoSettings, error: (any Error)?)
```

## Parameters

- `output`: The photo output performing the capture.
- `resolvedSettings`: An object describing the settings used for this capture. Match this object’s [`uniqueID`](../avcapturephotosettings/uniqueid.md) value to the [`uniqueID`](../avcapturephotosettings/uniqueid.md) property of the photo settings object you initiated capture with to determine which capture request this delegate call corresponds to. You can also use this object to find out which values the photo output has chosen for automatic settings.
- `error`: If the capture process did not complete successfully, an error object describing the failure; otherwise, `nil`.

## Mentioned in

- [Capturing photos in RAW and Apple ProRAW formats](../capturing-photos-in-raw-and-apple-proraw-formats.md)
- [Tracking photo capture progress](../tracking-photo-capture-progress.md)

## Discussion

The photo output calls this method when the entire capture process has finished, and no more delegate messages will be sent for this capture request. Use this time to clean up any resources you’ve allocated that relate to this capture request.

## See Also

### Monitoring capture progress

- [`photoOutput(_:willBeginCaptureFor:)`](photooutput(__willbegincapturefor_)~e14024.md) — Notifies the delegate that the capture output has resolved settings and will soon begin its capture process.
- [`photoOutput(_:willCapturePhotoFor:)`](photooutput(__willcapturephotofor_)~78ff84.md) — Notifies the delegate that photo capture is about to occur.
- [`photoOutput(_:didCapturePhotoFor:)`](photooutput(__didcapturephotofor_)~b921c2.md) — Notifies the delegate that the photo has been taken.
