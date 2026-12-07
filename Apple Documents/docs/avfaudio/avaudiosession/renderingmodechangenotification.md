---
title: "renderingModeChangeNotification"
path: /documentation/avfaudio/avaudiosession/renderingmodechangenotification
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/renderingmodechangenotification
kind: property
module: AVFAudio
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, tvOS 17.2+"
---

# renderingModeChangeNotification

*Type Property*

A notification the system posts when the rendering mode changes.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, tvOS 17.2+

```swift
class let renderingModeChangeNotification: NSNotification.Name
```

## Topics

### User information keys

- [`AVAudioSessionRenderingModeNewRenderingModeKey`](../avaudiosessionrenderingmodenewrenderingmodekey.md) — A key to retrieve an integer value that represents the new resolved rendering mode.

## See Also

### Inspecting rendering capabilities

- [`renderingMode`](renderingmode-swift.property.md) — The current audio session’s rendering mode.
- [`AVAudioSession.RenderingMode`](renderingmode-swift.enum.md) — Audio session rendering mode identifiers.
- [`supportedOutputChannelLayouts`](supportedoutputchannellayouts.md) — The array of channel layouts that the current route supports.
- [`renderingCapabilitiesChangeNotification`](renderingcapabilitieschangenotification.md) — A notification the system posts when the rendering capabilities change.
- [`spatialPlaybackCapabilitiesChangedNotification`](spatialplaybackcapabilitieschangednotification.md) — A notification the system posts when its spatial playback capabilities change.
