---
title: "spectral"
path: /documentation/avfoundation/avaudiotimepitchalgorithm/spectral
url: https://developer.apple.com/documentation/avfoundation/avaudiotimepitchalgorithm/spectral
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# spectral

*Type Property*

A highest-quality time pitch algorithm that’s suitable for music.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
static let spectral: AVAudioTimePitchAlgorithm
```

## Discussion

This is the most computationally intensive, and uses a variable rate from `1/32` to `32`.

## See Also

### Constants

- [`timeDomain`](timedomain.md) — A modest quality time pitch algorithm that’s suitable for voice.
- [`varispeed`](varispeed.md) — A high-quality time pitch algorithm that doesn’t perform pitch correction.
- [`lowQualityZeroLatency`](lowqualityzerolatency.md) — A low-quality and very low computationally intensive pitch algorithm. *(deprecated)*
