---
title: "selectedPolarPattern"
path: /documentation/avfaudio/avaudiosessiondatasourcedescription/selectedpolarpattern
url: https://developer.apple.com/documentation/avfaudio/avaudiosessiondatasourcedescription/selectedpolarpattern
kind: property
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+"
---

# selectedPolarPattern

*Instance Property*

The data source’s active polar pattern.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+

```swift
var selectedPolarPattern: AVAudioSession.PolarPattern? { get }
```

## Discussion

If this value is [`nil`](../../objectivec/nil-227m0.md), the data source doesn’t support directivity configuration.

## See Also

### Configuring microphone directivity

- [`supportedPolarPatterns`](supportedpolarpatterns.md) — The set of directivity configurations supported by the data source.
- [`preferredPolarPattern`](preferredpolarpattern.md) — The preferred directivity configuration for the data source.
- [`setPreferredPolarPattern(_:)`](setpreferredpolarpattern(__)~bec492.md) — Selects the preferred directivity configuration for the data source.
- [`AVAudioSession.PolarPattern`](../avaudiosession/polarpattern.md) — Constants that describe the possible polar patterns of the data source on an iOS device.
