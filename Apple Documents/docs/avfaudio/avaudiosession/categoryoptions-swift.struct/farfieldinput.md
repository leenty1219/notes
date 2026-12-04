---
title: "farFieldInput"
path: /documentation/avfaudio/avaudiosession/categoryoptions-swift.struct/farfieldinput
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/categoryoptions-swift.struct/farfieldinput
kind: property
module: AVFAudio
platforms: "iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+"
---

# farFieldInput

*Type Property*

This option should be used if a session prefers to use FarFieldInput when available. This option is only valid with categories that support input - [`playAndRecord`](../category-swift.struct/playandrecord.md), [`record`](../category-swift.struct/record.md), and `AVAudioSessionMultiRoute` with [`dualRoute`](../mode-swift.struct/dualroute.md).

**Availability:** iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+

```swift
static var farFieldInput: AVAudioSession.CategoryOptions { get }
```

## Discussion

- This option requires `AVAudioSessionCategoryOptionAllowBluetoothHFP` to be set. Otherwise error will be returned.
- Support for this can be queried on input ports via the BluetoothMicrophone interface on a port, via its member `farFieldCapture.isSupported`.
- Active sessions can see if far-field input is enabled on a bluetooth audio device by querying the BluetoothMicrophone interface of the input port of the current route for: `farFieldCapture.isEnabled`.

## See Also

### Getting standard category options

- [`allowAirPlay`](allowairplay.md) — An option that determines whether you can stream audio from this session to AirPlay devices.
- [`allowBluetooth`](allowbluetooth.md) — An option that determines whether Bluetooth hands-free devices appear as available input routes. *(deprecated)*
- [`allowBluetoothA2DP`](allowbluetootha2dp.md) — An option that determines whether you can stream audio from this session to Bluetooth devices that support the Advanced Audio Distribution Profile (A2DP).
- [`allowBluetoothHFP`](allowbluetoothhfp.md) — An option that makes Bluetooth Hands-Free Profile (HFP) devices available for audio input.
- [`bluetoothHighQualityRecording`](bluetoothhighqualityrecording.md) — An option that indicates to enable high-quality audio for input and output routes.
- [`defaultToSpeaker`](defaulttospeaker.md) — An option that determines whether audio from the session defaults to the built-in speaker instead of the receiver.
- [`duckOthers`](duckothers.md) — An option that reduces the volume of other audio sessions while audio from this session plays.
- [`interruptSpokenAudioAndMixWithOthers`](interruptspokenaudioandmixwithothers.md) — An option that determines whether to pause spoken audio content from other sessions when your app plays its audio.
- [`mixWithOthers`](mixwithothers.md) — An option that indicates whether audio from this session mixes with audio from active sessions in other audio apps.
- [`overrideMutedMicrophoneInterruption`](overridemutedmicrophoneinterruption.md) — An option that indicates whether the system interrupts the audio session when it mutes the built-in microphone.
