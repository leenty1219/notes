---
title: "iso"
path: /documentation/avfoundation/avcapturedevice/iso
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/iso
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# iso

*Instance Property*

The current exposure ISO value.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var iso: Float { get }
```

## Discussion

This property controls the sensor’s sensitivity to light by applying a gain value to the signal. This value is between the active format’s [`minISO`](format/miniso.md) and [`maxISO`](format/maxiso.md) values. Higher values result in noisier images.

To set the ISO, call the [`setExposureModeCustom(duration:iso:completionHandler:)`](setexposuremodecustom(duration_iso_completionhandler_)~8ba315.md) method.

This property is key-value observable.

## See Also

### Configuring exposure manually

- [`setExposureModeCustom(duration:iso:completionHandler:)`](setexposuremodecustom(duration_iso_completionhandler_)~8ba315.md) — Sets the exposure mode to a custom state, and locks exposure duration and ISO at explicit values.
- [`setExposureModeCustom(lensAperture:duration:iso:completionHandler:)`](setexposuremodecustom(lensaperture_duration_iso_completionhandler_)~75e818.md) — Sets a custom exposure mode with the specified lens aperture, exposure duration, and ISO values.
- [`autoExposureDuration`](autoexposureduration.md) — A special value that may be passed as the duration parameter of a device’s `setExposureModeCustom...` methods to allow the system’s auto-exposure system to manage the exposure duration.
- [`autoISO`](autoiso.md) — A special value that may be passed as the ISO parameter of a device’s `setExposureModeCustom...` methods to allow the system’s auto-exposure system to manage the gain value.
- [`autoLensAperture`](autolensaperture.md) — A special value that may be passed as the lensAperture parameter of a device’s `setExposureModeCustom...` methods to allow the system’s auto-exposure system to manage the aperture.
- [`currentLensAperture`](currentlensaperture.md) — A special value that may be passed as the lensAperture parameter of a device’s `setExposureModeCustom...` methods to lock at the current position.
- [`exposureDuration`](exposureduration.md) — The length of time over which exposure takes place.
- [`lensAperture`](lensaperture.md) — The size of the lens diaphragm.
- [`activeMaxExposureDuration`](activemaxexposureduration.md) — The maximum exposure duration, in seconds, defined in the autoexposure algorithm.
- [`automaticallyAdjustsExposureDuration`](automaticallyadjustsexposureduration.md) — This property reports true whenever exposureDuration is unlocked, either by setting exposureMode to one of the automatic modes, or by passing `AVCaptureExposureDurationAuto` to the duration parameter of [`setExposureModeCustom(duration:i...
- [`automaticallyAdjustsISO`](automaticallyadjustsiso.md) — This property reports true whenever ISO is unlocked, either by setting exposureMode to one of the automatic modes, or by passing `AVCaptureISOAuto` to the ISO parameter of [`setExposureModeCustom(duration:iso:completionHandler:)`](setexp...
- [`automaticallyAdjustsLensAperture`](automaticallyadjustslensaperture.md) — This property reports true whenever lensAperture is unlocked, either by setting exposureMode to one of the automatic modes, or by passing `AVCaptureLensApertureAuto` to the aperture parameter of [`setExposureModeCustom(lensAperture:durat...
- [`autoExposureLensApertureRateLimit`](autoexposurelensapertureratelimit.md) — Specifies a rate limit for aperture motion, whenever auto-exposure is active.
