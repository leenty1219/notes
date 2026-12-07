---
title: "supportedPolarPatterns"
path: /documentation/avfaudio/avaudiosessiondatasourcedescription/supportedpolarpatterns
url: https://developer.apple.com/documentation/avfaudio/avaudiosessiondatasourcedescription/supportedpolarpatterns
kind: property
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+"
---

# supportedPolarPatterns

*Instance Property*

The set of directivity configurations supported by the data source.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+

```swift
var supportedPolarPatterns: [AVAudioSession.PolarPattern]? { get }
```

## Discussion

This property returns an array of one or more polar patterns, or [`nil`](../../objectivec/nil-227m0.md) if the data source doesn’t support directivity configuration. This feature is available only on the built-in microphone port for certain devices.

## See Also

### Configuring microphone directivity

- [`selectedPolarPattern`](selectedpolarpattern.md) — The data source’s active polar pattern.
- [`preferredPolarPattern`](preferredpolarpattern.md) — The preferred directivity configuration for the data source.
- [`setPreferredPolarPattern(_:)`](setpreferredpolarpattern(__)~bec492.md) — Selects the preferred directivity configuration for the data source.
- [`AVAudioSession.PolarPattern`](../avaudiosession/polarpattern.md) — Constants that describe the possible polar patterns of the data source on an iOS device.
