---
title: "automaticallyEnablesExposureSignals"
path: /documentation/avfoundation/avcapturedevice/automaticallyenablesexposuresignals
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/automaticallyenablesexposuresignals
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+"
---

# automaticallyEnablesExposureSignals

*Instance Property*

When true (the default), capture sessions may automatically modify `enabledExposureSignals` based on changes to other device or session properties.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+

```swift
var automaticallyEnablesExposureSignals: Bool { get set }
```

## Discussion

The `enabledExposureSignals` property can only be assigned when `automaticallyEnablesExposureSignals` is false, otherwise assignments to `enabledExposureSignals` will throw an exception.

> **Throws**
>
> `NSGenericException` if assigned without first obtaining exclusive access to the receiver using [`lockForConfiguration()`](lockforconfiguration().md).

## See Also

### Configuring exposure signals

- [`activeExposureSignals`](activeexposuresignals.md) — Reports which characteristics the auto exposure system associates with the current scene. Auto exposure may adjust properties such as lens aperture size based on these factors. This property is key-value observable.
- [`enabledExposureSignals`](enabledexposuresignals.md) — Can be assigned to control which characteristics AE should use in its decision making, must be a subset of supportedExposureSignals.
- [`supportedExposureSignals`](supportedexposuresignals.md) — Indicates what values can be included in `enabledExposureSignals`. This property is key-value observable.
- [`AVCaptureDeviceExposureSignal`](../avcapturedeviceexposuresignal.md) — Values that can be used to configure the auto exposure system via [`enabledExposureSignals`](enabledexposuresignals.md) and associated methods.
