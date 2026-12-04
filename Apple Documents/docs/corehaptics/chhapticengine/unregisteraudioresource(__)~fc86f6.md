---
title: "unregisterAudioResource(_:)"
path: /documentation/corehaptics/chhapticengine/unregisteraudioresource(_:)
url: https://developer.apple.com/documentation/corehaptics/chhapticengine/unregisteraudioresource(_:)
kind: method
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# unregisterAudioResource(_:)

*Instance Method*

Unregisters an external audio file that you previously registered with the engine.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
func unregisterAudioResource(_ resourceID: CHHapticAudioResourceID) throws
```

## Parameters

- `resourceID`: The ID of the audio resource you’d like to unregister.

## See Also

### Registering Audio Resources

- [`registerAudioResource(_:options:)`](registeraudioresource(__options_)~ba4c02.md) — Registers an external audio to use as a custom waveform.
- [`CHHapticAudioResourceID`](../chhapticaudioresourceid.md) — A type that identifies a custom audio resource.
