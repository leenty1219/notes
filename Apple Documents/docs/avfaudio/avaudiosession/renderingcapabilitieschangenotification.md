---
title: "renderingCapabilitiesChangeNotification"
path: /documentation/avfaudio/avaudiosession/renderingcapabilitieschangenotification
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/renderingcapabilitieschangenotification
kind: property
module: AVFAudio
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, tvOS 17.2+"
---

# renderingCapabilitiesChangeNotification

*Type Property*

A notification the system posts when the rendering capabilities change.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, tvOS 17.2+

```swift
class let renderingCapabilitiesChangeNotification: NSNotification.Name
```

## See Also

### Inspecting rendering capabilities

- [`renderingMode`](renderingmode-swift.property.md) — The current audio session’s rendering mode.
- [`AVAudioSession.RenderingMode`](renderingmode-swift.enum.md) — Audio session rendering mode identifiers.
- [`renderingModeChangeNotification`](renderingmodechangenotification.md) — A notification the system posts when the rendering mode changes.
- [`supportedOutputChannelLayouts`](supportedoutputchannellayouts.md) — The array of channel layouts that the current route supports.
- [`spatialPlaybackCapabilitiesChangedNotification`](spatialplaybackcapabilitieschangednotification.md) — A notification the system posts when its spatial playback capabilities change.
