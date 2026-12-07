---
title: "activeExternalDisplayFrameRate"
path: /documentation/avfoundation/avcaptureexternaldisplayconfigurator/activeexternaldisplayframerate
url: https://developer.apple.com/documentation/avfoundation/avcaptureexternaldisplayconfigurator/activeexternaldisplayframerate
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# activeExternalDisplayFrameRate

*Instance Property*

The currently configured frame rate on the external display that’s displaying the preview layer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var activeExternalDisplayFrameRate: Double { get }
```

## Discussion

Observe this property to determine if the configured frame rate matches the max frame rate ([`activeVideoMinFrameDuration`](../avcapturedevice/activevideominframeduration.md)) of the device. When the [`isActive`](isactive.md) property becomes `false`, this property changes to 0.

## See Also

### Inspecting the configurator

- [`device`](device.md) — The device for which the coordinator configures the preview layer.
- [`isActive`](isactive.md) — This property tells you whether the configurator is actively configuring the external display.
- [`previewLayer`](previewlayer.md) — The layer for which the configurator adjusts display properties to match the device’s state.
