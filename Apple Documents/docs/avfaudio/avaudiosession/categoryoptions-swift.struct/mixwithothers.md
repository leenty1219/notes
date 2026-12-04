---
title: "mixWithOthers"
path: /documentation/avfaudio/avaudiosession/categoryoptions-swift.struct/mixwithothers
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/categoryoptions-swift.struct/mixwithothers
kind: property
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# mixWithOthers

*Type Property*

An option that indicates whether audio from this session mixes with audio from active sessions in other audio apps.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
static var mixWithOthers: AVAudioSession.CategoryOptions { get }
```

## Discussion

You can set this option explicitly only if the audio session category is [`playAndRecord`](../category-swift.struct/playandrecord.md), [`playback`](../category-swift.struct/playback.md), or [`multiRoute`](../category-swift.struct/multiroute.md). If you set the audio session category to [`ambient`](../category-swift.struct/ambient.md), the session automatically sets this option. Likewise, setting the [`duckOthers`](duckothers.md) or [`interruptSpokenAudioAndMixWithOthers`](interruptspokenaudioandmixwithothers.md) options also enables this option.

Clearing this option and then activating your session interrupts other audio sessions. If you set this option, your app mixes its audio with audio playing in background apps, such as the Music app.

## See Also

### Getting standard category options

- [`allowAirPlay`](allowairplay.md) — An option that determines whether you can stream audio from this session to AirPlay devices.
- [`allowBluetooth`](allowbluetooth.md) — An option that determines whether Bluetooth hands-free devices appear as available input routes. *(deprecated)*
- [`allowBluetoothA2DP`](allowbluetootha2dp.md) — An option that determines whether you can stream audio from this session to Bluetooth devices that support the Advanced Audio Distribution Profile (A2DP).
- [`allowBluetoothHFP`](allowbluetoothhfp.md) — An option that makes Bluetooth Hands-Free Profile (HFP) devices available for audio input.
- [`bluetoothHighQualityRecording`](bluetoothhighqualityrecording.md) — An option that indicates to enable high-quality audio for input and output routes.
- [`defaultToSpeaker`](defaulttospeaker.md) — An option that determines whether audio from the session defaults to the built-in speaker instead of the receiver.
- [`duckOthers`](duckothers.md) — An option that reduces the volume of other audio sessions while audio from this session plays.
- [`farFieldInput`](farfieldinput.md) — This option should be used if a session prefers to use FarFieldInput when available. This option is only valid with categories that support input - [`playAndRecord`](../category-swift.struct/playandrecord.md), [`record`](../category-swif...
- [`interruptSpokenAudioAndMixWithOthers`](interruptspokenaudioandmixwithothers.md) — An option that determines whether to pause spoken audio content from other sessions when your app plays its audio.
- [`overrideMutedMicrophoneInterruption`](overridemutedmicrophoneinterruption.md) — An option that indicates whether the system interrupts the audio session when it mutes the built-in microphone.
