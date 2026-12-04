---
title: "outputPresentationLatency"
path: /documentation/avfaudio/avaudionode/outputpresentationlatency
url: https://developer.apple.com/documentation/avfaudio/avaudionode/outputpresentationlatency
kind: property
module: AVFAudio
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# outputPresentationLatency

*Instance Property*

The maximum render pipeline latency downstream of the node, in seconds.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var outputPresentationLatency: TimeInterval { get }
```

## Discussion

This latency describes the maximum time it takes to present the audio at the output of a node.

## See Also

### Getting audio node properties

- [`withAUAudioUnit(_:)`](withauaudiounit(__)~f1902e.md) — Provides scoped access to the node’s AUAudioUnit
- [`auAudioUnit`](auaudiounit-1gu8g.md) — An audio unit object that wraps or underlies the implementation’s audio unit. *(deprecated)*
- [`latency`](latency.md) — The processing latency of the node, in seconds.
