---
title: "photoOutput(_:willBeginCaptureFor:)"
path: /documentation/avfoundation/avcapturephotocapturedelegate/photooutput(_:willbegincapturefor:)
url: https://developer.apple.com/documentation/avfoundation/avcapturephotocapturedelegate/photooutput(_:willbegincapturefor:)
kind: method
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# photoOutput(_:willBeginCaptureFor:)

*Instance Method*

Notifies the delegate that the capture output has resolved settings and will soon begin its capture process.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
optional func photoOutput(_ output: AVCapturePhotoOutput, willBeginCaptureFor resolvedSettings: AVCaptureResolvedPhotoSettings)
```

## Parameters

- `output`: The photo output performing the capture.
- `resolvedSettings`: An object describing the settings used for this capture. Match this object’s [`uniqueID`](../avcapturephotosettings/uniqueid.md) value to the [`uniqueID`](../avcapturephotosettings/uniqueid.md) property of the photo settings object you initiated capture with to determine which capture request this delegate call corresponds to. You can also use this object to find out which values the photo output has chosen for automatic settings.

## Mentioned in

- [Capturing and saving Live Photos](../capturing-and-saving-live-photos.md)
- [Tracking photo capture progress](../tracking-photo-capture-progress.md)

## Discussion

The photo output calls this method when it has committed to a choice of settings and will soon begin the capture process. This call occurs as early as possible after your call to the [`capturePhoto(with:delegate:)`](../avcapturephotooutput/capturephoto(with_delegate_)~bcf59a.md) method, letting you know what to expect for other delegate method calls related to the same capture.

Use this method and the [`AVCaptureResolvedPhotoSettings`](../avcaptureresolvedphotosettings.md) it provides to find out at the earliest possible opportunity which values the photo output has chosen for automatic settings, and what the output dimensions for captured images and movies will be. For example, if you requested capture with the [`flashMode`](../avcapturephotosettings/flashmode.md) property set to [`AVCaptureDevice.FlashMode.auto`](../avcapturedevice/flashmode-swift.enum/auto.md), the resolved photo settings’ [`isFlashEnabled`](../avcaptureresolvedphotosettings/isflashenabled.md) property indicates whether the flash will fire during capture.

## See Also

### Monitoring capture progress

- [`photoOutput(_:willCapturePhotoFor:)`](photooutput(__willcapturephotofor_)~78ff84.md) — Notifies the delegate that photo capture is about to occur.
- [`photoOutput(_:didCapturePhotoFor:)`](photooutput(__didcapturephotofor_)~b921c2.md) — Notifies the delegate that the photo has been taken.
- [`photoOutput(_:didFinishCaptureFor:error:)`](photooutput(__didfinishcapturefor_error_)~a261bf.md) — Notifies the delegate that the capture process is complete.
