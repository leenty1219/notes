---
title: "CHHapticAudioResourceKeyLoopEnabled"
path: /documentation/corehaptics/chhapticaudioresourcekeyloopenabled
url: https://developer.apple.com/documentation/corehaptics/chhapticaudioresourcekeyloopenabled
kind: var
module: Core Haptics
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# CHHapticAudioResourceKeyLoopEnabled

*Global Variable*

A key for a Boolean value that indicates whether to loop audio playback.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
let CHHapticAudioResourceKeyLoopEnabled: String
```

## Discussion

Set a [`true`](../swift/true.md) value for this key to loop the contents of an audio file.

The default value is [`false`](../swift/false.md).

## See Also

### Audio Resource Keys

- [`CHHapticAudioResourceKeyUseVolumeEnvelope`](chhapticaudioresourcekeyusevolumeenvelope.md) — A key for a Boolean value that indicates whether audio file playback fades in and out using an envelope.
- [`CHHapticAudioResourceKey`](chhapticaudioresourcekey.md) — A type alias for a key that identifies the playback behavior of an audio resource.
