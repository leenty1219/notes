---
title: "varispeed"
path: /documentation/avfoundation/avaudiotimepitchalgorithm/varispeed
url: https://developer.apple.com/documentation/avfoundation/avaudiotimepitchalgorithm/varispeed
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# varispeed

*Type Property*

A high-quality time pitch algorithm that doesn’t perform pitch correction.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
static let varispeed: AVAudioTimePitchAlgorithm
```

## Discussion

The pitch varies with the rate, and supports variable rates from `1/32` to `32`.

## See Also

### Constants

- [`timeDomain`](timedomain.md) — A modest quality time pitch algorithm that’s suitable for voice.
- [`spectral`](spectral.md) — A highest-quality time pitch algorithm that’s suitable for music.
- [`lowQualityZeroLatency`](lowqualityzerolatency.md) — A low-quality and very low computationally intensive pitch algorithm. *(deprecated)*
