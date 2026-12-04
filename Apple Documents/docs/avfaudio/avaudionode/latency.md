---
title: "latency"
path: /documentation/avfaudio/avaudionode/latency
url: https://developer.apple.com/documentation/avfaudio/avaudionode/latency
kind: property
module: AVFAudio
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# latency

*Instance Property*

The processing latency of the node, in seconds.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var latency: TimeInterval { get }
```

## Discussion

This latency reflects the delay due to signal processing. A value of `0` indicates either no latency or an unknown latency.

## See Also

### Getting audio node properties

- [`withAUAudioUnit(_:)`](withauaudiounit(__)~f1902e.md) — Provides scoped access to the node’s AUAudioUnit
- [`auAudioUnit`](auaudiounit-1gu8g.md) — An audio unit object that wraps or underlies the implementation’s audio unit. *(deprecated)*
- [`outputPresentationLatency`](outputpresentationlatency.md) — The maximum render pipeline latency downstream of the node, in seconds.
