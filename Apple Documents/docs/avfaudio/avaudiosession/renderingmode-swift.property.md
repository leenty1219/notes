---
title: "renderingMode"
path: /documentation/avfaudio/avaudiosession/renderingmode-swift.property
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/renderingmode-swift.property
kind: property
module: AVFAudio
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, tvOS 17.2+"
---

# renderingMode

*Instance Property*

The current audio session’s rendering mode.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, tvOS 17.2+

```swift
var renderingMode: AVAudioSession.RenderingMode { get }
```

## Discussion

The value of this property is [`AVAudioSession.RenderingMode.notApplicable`](renderingmode-swift.enum/notapplicable.md) in the following cases:

- The currently selected port isn’t of type [`carAudio`](port/caraudio.md) or, in iOS 18 and later, [`airPlay`](port/airplay.md).
- Your app uses a playback API other than [`AVPlayer`](../../avfoundation/avplayer.md) or [`AVSampleBufferAudioRenderer`](../../avfoundation/avsamplebufferaudiorenderer.md).
- Playback isn’t currently active.
- The audio session is inactive, muted, or not eligible for Now Playing.

## See Also

### Inspecting rendering capabilities

- [`AVAudioSession.RenderingMode`](renderingmode-swift.enum.md) — Audio session rendering mode identifiers.
- [`renderingModeChangeNotification`](renderingmodechangenotification.md) — A notification the system posts when the rendering mode changes.
- [`supportedOutputChannelLayouts`](supportedoutputchannellayouts.md) — The array of channel layouts that the current route supports.
- [`renderingCapabilitiesChangeNotification`](renderingcapabilitieschangenotification.md) — A notification the system posts when the rendering capabilities change.
- [`spatialPlaybackCapabilitiesChangedNotification`](spatialplaybackcapabilitieschangednotification.md) — A notification the system posts when its spatial playback capabilities change.
