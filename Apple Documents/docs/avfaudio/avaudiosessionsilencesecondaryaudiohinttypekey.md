---
title: "AVAudioSessionSilenceSecondaryAudioHintTypeKey"
path: /documentation/avfaudio/avaudiosessionsilencesecondaryaudiohinttypekey
url: https://developer.apple.com/documentation/avfaudio/avaudiosessionsilencesecondaryaudiohinttypekey
kind: var
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioSessionSilenceSecondaryAudioHintTypeKey

*Global Variable*

A user info key that you use to retrieve the silence secondary audio hint type.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let AVAudioSessionSilenceSecondaryAudioHintTypeKey: String
```

## Discussion

The associated value is an [`NSNumber`](../foundation/nsnumber.md) representing the silence secondary audio hint type. See [`AVAudioSession.SilenceSecondaryAudioHintType`](avaudiosession/silencesecondaryaudiohinttype.md) for supported values.
