---
title: "shouldMatchFrameRate"
path: /documentation/avfoundation/avcaptureexternaldisplayconfiguration/shouldmatchframerate
url: https://developer.apple.com/documentation/avfoundation/avcaptureexternaldisplayconfiguration/shouldmatchframerate
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# shouldMatchFrameRate

*Instance Property*

A property indicating whether the frame rate of the external display should be configured to match the camera’s frame rate.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var shouldMatchFrameRate: Bool { get set }
```

## Discussion

If you want to configure your [`AVCaptureVideoPreviewLayer`](../avcapturevideopreviewlayer.md) to match its source [`activeVideoMinFrameDuration`](../avcapturedevice/activevideominframeduration.md), set [`shouldMatchFrameRate`](shouldmatchframerate.md) to `true`. The default value is `false`.

## See Also

### Modifying the configuration

- [`bypassColorSpaceConversion`](bypasscolorspaceconversion.md) — A property indicating whether the color space of the configurator’s preview layer should be preserved on the output display by avoiding color space conversions.
- [`preferredResolution`](preferredresolution.md) — Your preferred external display resolution.
