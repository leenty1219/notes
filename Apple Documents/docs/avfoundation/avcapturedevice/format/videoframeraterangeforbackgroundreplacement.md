---
title: "videoFrameRateRangeForBackgroundReplacement"
path: /documentation/avfoundation/avcapturedevice/format/videoframeraterangeforbackgroundreplacement
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/videoframeraterangeforbackgroundreplacement
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# videoFrameRateRangeForBackgroundReplacement

*Instance Property*

The minimum and maximum frame rates available when Background Replacement is active.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
var videoFrameRateRangeForBackgroundReplacement: AVFrameRateRange? { get }
```

## Discussion

Devices may support a limited frame rate range when Background Replacement is active. If this device format doesn’t support this feature, the value of this property is `nil`.

## See Also

### Determining background replacement support

- [`isBackgroundReplacementSupported`](isbackgroundreplacementsupported.md) — A Boolean value that indicates whether the format supports background replacement.
