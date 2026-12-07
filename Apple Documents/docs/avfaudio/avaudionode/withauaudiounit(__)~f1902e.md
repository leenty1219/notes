---
title: "withAUAudioUnit(_:)"
path: /documentation/avfaudio/avaudionode/withauaudiounit(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudionode/withauaudiounit(_:)
kind: method
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# withAUAudioUnit(_:)

*Instance Method*

Provides scoped access to the node’s AUAudioUnit

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
func withAUAudioUnit<R, E>(_ body: (borrowing AUAudioUnit) throws(E) -> R) throws(E) -> R where E : Error
```

## Parameters

- `body`: A closure that receives the AUAudioUnit instance

## Return Value

The value returned by the closure

## Discussion

This method provides thread-safe, scoped access to the underlying AUAudioUnit. The audio unit reference is only valid within the closure and must not be retained or accessed outside of it.

> **Throws**
>
> Rethrows any error thrown by the closure

## See Also

### Getting audio node properties

- [`auAudioUnit`](auaudiounit-1gu8g.md) — An audio unit object that wraps or underlies the implementation’s audio unit. *(deprecated)*
- [`latency`](latency.md) — The processing latency of the node, in seconds.
- [`outputPresentationLatency`](outputpresentationlatency.md) — The maximum render pipeline latency downstream of the node, in seconds.
