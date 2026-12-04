---
title: "activeExposureSignals"
path: /documentation/avfoundation/avcapturedevice/activeexposuresignals
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/activeexposuresignals
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+"
---

# activeExposureSignals

*Instance Property*

Reports which characteristics the auto exposure system associates with the current scene. Auto exposure may adjust properties such as lens aperture size based on these factors. This property is key-value observable.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+

```swift
var activeExposureSignals: Set<AVCaptureDeviceExposureSignal> { get }
```

## See Also

### Configuring exposure signals

- [`enabledExposureSignals`](enabledexposuresignals.md) — Can be assigned to control which characteristics AE should use in its decision making, must be a subset of supportedExposureSignals.
- [`supportedExposureSignals`](supportedexposuresignals.md) — Indicates what values can be included in `enabledExposureSignals`. This property is key-value observable.
- [`automaticallyEnablesExposureSignals`](automaticallyenablesexposuresignals.md) — When true (the default), capture sessions may automatically modify `enabledExposureSignals` based on changes to other device or session properties.
- [`AVCaptureDeviceExposureSignal`](../avcapturedeviceexposuresignal.md) — Values that can be used to configure the auto exposure system via [`enabledExposureSignals`](enabledexposuresignals.md) and associated methods.
