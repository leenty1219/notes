---
title: "preferredPolarPattern"
path: /documentation/avfaudio/avaudiosessiondatasourcedescription/preferredpolarpattern
url: https://developer.apple.com/documentation/avfaudio/avaudiosessiondatasourcedescription/preferredpolarpattern
kind: property
module: AVFAudio
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+"
---

# preferredPolarPattern

*Instance Property*

The preferred directivity configuration for the data source.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+

```swift
var preferredPolarPattern: AVAudioSession.PolarPattern? { get }
```

## Discussion

If this value is [`nil`](../../objectivec/nil-227m0.md), the data source doesn’t support directivity configuration, or you haven’t selected a preferred polar pattern.

## See Also

### Configuring microphone directivity

- [`selectedPolarPattern`](selectedpolarpattern.md) — The data source’s active polar pattern.
- [`supportedPolarPatterns`](supportedpolarpatterns.md) — The set of directivity configurations supported by the data source.
- [`setPreferredPolarPattern(_:)`](setpreferredpolarpattern(__)~bec492.md) — Selects the preferred directivity configuration for the data source.
- [`AVAudioSession.PolarPattern`](../avaudiosession/polarpattern.md) — Constants that describe the possible polar patterns of the data source on an iOS device.
