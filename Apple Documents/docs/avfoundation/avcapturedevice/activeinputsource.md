---
title: "activeInputSource"
path: /documentation/avfoundation/avcapturedevice/activeinputsource
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/activeinputsource
kind: property
module: AVFoundation
platforms: "macOS 10.7+"
---

# activeInputSource

*Instance Property*

The currently active input source of the device.

**Availability:** macOS 10.7+

```swift
var activeInputSource: AVCaptureDevice.InputSource? { get set }
```

## Discussion

You must call [`lockForConfiguration()`](lockforconfiguration().md) before attempting to set a format. Setting a format that isn’t present in the [`inputSources`](inputsources.md) array results in an exception.

This property is key-value observable.

## See Also

### Configuring input sources

- [`inputSources`](inputsources.md) — An array of input sources that the device supports.
- [`AVCaptureDevice.InputSource`](inputsource.md) — A distinct input source on a capture device.
