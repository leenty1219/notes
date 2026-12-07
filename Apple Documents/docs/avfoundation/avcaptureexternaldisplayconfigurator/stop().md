---
title: "stop()"
path: /documentation/avfoundation/avcaptureexternaldisplayconfigurator/stop()
url: https://developer.apple.com/documentation/avfoundation/avcaptureexternaldisplayconfigurator/stop()
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# stop()

*Instance Method*

Forces the external display configurator to asynchronously stop configuring the external display.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
func stop()
```

## Discussion

Call [`stop()`](stop().md) to force the [`AVCaptureExternalDisplayConfigurator`](../avcaptureexternaldisplayconfigurator.md) to asynchronously stop configuring the external display. Once stopped, the [`isActive`](isactive.md) property changes to `false` and the [`activeExternalDisplayFrameRate`](activeexternaldisplayframerate.md) becomes 0.
