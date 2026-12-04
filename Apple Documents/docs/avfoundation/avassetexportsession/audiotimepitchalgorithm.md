---
title: "audioTimePitchAlgorithm"
path: /documentation/avfoundation/avassetexportsession/audiotimepitchalgorithm
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/audiotimepitchalgorithm
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# audioTimePitchAlgorithm

*Instance Property*

A processing algorithm for managing audio pitch for scaled audio edits.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var audioTimePitchAlgorithm: AVAudioTimePitchAlgorithm { get set }
```

## Discussion

The default value is [`spectral`](../avaudiotimepitchalgorithm/spectral.md).

## See Also

### Configuring audio output

- [`audioMix`](audiomix.md) — The parameters for audio mixing and an indication of whether to enable nondefault audio mixing for export.
