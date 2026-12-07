---
title: "timeDomain"
path: /documentation/avfoundation/avaudiotimepitchalgorithm/timedomain
url: https://developer.apple.com/documentation/avfoundation/avaudiotimepitchalgorithm/timedomain
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# timeDomain

*Type Property*

A modest quality time pitch algorithm that’s suitable for voice.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
static let timeDomain: AVAudioTimePitchAlgorithm
```

## Discussion

This is less computationally intensive than [`spectral`](spectral.md), and uses a variable rate from `1/32` to `32`.

## See Also

### Constants

- [`varispeed`](varispeed.md) — A high-quality time pitch algorithm that doesn’t perform pitch correction.
- [`spectral`](spectral.md) — A highest-quality time pitch algorithm that’s suitable for music.
- [`lowQualityZeroLatency`](lowqualityzerolatency.md) — A low-quality and very low computationally intensive pitch algorithm. *(deprecated)*
