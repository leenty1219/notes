---
title: "lowQualityZeroLatency"
path: /documentation/avfoundation/avaudiotimepitchalgorithm/lowqualityzerolatency
url: https://developer.apple.com/documentation/avfoundation/avaudiotimepitchalgorithm/lowqualityzerolatency
kind: property
module: AVFoundation
platforms: "iOS 7.0+ (deprecated 15.0), iPadOS 7.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), tvOS 9.0+ (deprecated 15.0), watchOS 1.0+ (deprecated 8.0)"
---

# lowQualityZeroLatency

*Type Property*

A low-quality and very low computationally intensive pitch algorithm.

**Availability:** iOS 7.0+ (deprecated 15.0), iPadOS 7.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), tvOS 9.0+ (deprecated 15.0), watchOS 1.0+ (deprecated 8.0)

```swift
static let lowQualityZeroLatency: AVAudioTimePitchAlgorithm
```

## Discussion

This algorithm is suitable for brief fast-forward and rewind effects, as well as low-quality voice. The rate snaps to `{0.5, 0.666667, 0.8, 1.0, 1.25, 1.5, 2.0}`.

## See Also

### Constants

- [`timeDomain`](timedomain.md) — A modest quality time pitch algorithm that’s suitable for voice.
- [`varispeed`](varispeed.md) — A high-quality time pitch algorithm that doesn’t perform pitch correction.
- [`spectral`](spectral.md) — A highest-quality time pitch algorithm that’s suitable for music.
