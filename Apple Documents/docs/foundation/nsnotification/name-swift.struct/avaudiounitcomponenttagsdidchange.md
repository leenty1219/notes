---
title: "AVAudioUnitComponentTagsDidChange"
path: /documentation/foundation/nsnotification/name-swift.struct/avaudiounitcomponenttagsdidchange
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/avaudiounitcomponenttagsdidchange
kind: property
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# AVAudioUnitComponentTagsDidChange

*Type Property*

A notification that indicates when component tags change.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
static let AVAudioUnitComponentTagsDidChange: NSNotification.Name
```

## Discussion

The notification object contains the `AVAudioUnitComponent` object with the tags.

## See Also

### AVFAudio

- [`AVAudioEngineConfigurationChange`](avaudioengineconfigurationchange.md) — A notification the framework posts when the audio engine configuration changes.
- [`interruptionNotification`](../../../avfaudio/avaudiosession/interruptionnotification.md) — A notification the system posts when an audio interruption occurs. *(deprecated)*
- [`mediaServicesWereLostNotification`](../../../avfaudio/avaudiosession/mediaserviceswerelostnotification.md) — A notification the system posts when it terminates the media server.
- [`mediaServicesWereResetNotification`](../../../avfaudio/avaudiosession/mediaserviceswereresetnotification.md) — A notification the system posts when the media server restarts.
- [`routeChangeNotification`](../../../avfaudio/avaudiosession/routechangenotification.md) — A notification the system posts when its audio route changes.
- [`silenceSecondaryAudioHintNotification`](../../../avfaudio/avaudiosession/silencesecondaryaudiohintnotification.md) — A notification the system posts when the primary audio from other apps starts and stops.
