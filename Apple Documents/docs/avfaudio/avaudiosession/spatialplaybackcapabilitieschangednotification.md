---
title: "spatialPlaybackCapabilitiesChangedNotification"
path: /documentation/avfaudio/avaudiosession/spatialplaybackcapabilitieschangednotification
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/spatialplaybackcapabilitieschangednotification
kind: property
module: AVFAudio
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# spatialPlaybackCapabilitiesChangedNotification

*Type Property*

A notification the system posts when its spatial playback capabilities change.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
class let spatialPlaybackCapabilitiesChangedNotification: NSNotification.Name
```

## Discussion

The system posts this notification when spatial playback capabilities change due to a change in user preference.

The `userInfo` dictionary of this notification contains the [`AVAudioSessionSpatialAudioEnabledKey`](../avaudiosessionspatialaudioenabledkey.md) key, which indicates whether spatial audio is in an enabled state.

A route change may result in a change in the ability for the system to play spatial audio, so observe [`routeChangeNotification`](routechangenotification.md) and use the [`isSpatialAudioEnabled`](../avaudiosessionportdescription/isspatialaudioenabled.md) property to check if the current route supports spatialized playback.

## Topics

### User info keys

- [`AVAudioSessionSpatialAudioEnabledKey`](../avaudiosessionspatialaudioenabledkey.md) — A user info key that you use to retrieve the state of spatial playback.

## See Also

### Inspecting rendering capabilities

- [`renderingMode`](renderingmode-swift.property.md) — The current audio session’s rendering mode.
- [`AVAudioSession.RenderingMode`](renderingmode-swift.enum.md) — Audio session rendering mode identifiers.
- [`renderingModeChangeNotification`](renderingmodechangenotification.md) — A notification the system posts when the rendering mode changes.
- [`supportedOutputChannelLayouts`](supportedoutputchannellayouts.md) — The array of channel layouts that the current route supports.
- [`renderingCapabilitiesChangeNotification`](renderingcapabilitieschangenotification.md) — A notification the system posts when the rendering capabilities change.
