---
title: "builtInReceiver"
path: /documentation/avfaudio/avaudiosession/port/builtinreceiver
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/port/builtinreceiver
kind: property
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# builtInReceiver

*Type Property*

An output to the speaker you hold to your ear when you’re on a phone call.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let builtInReceiver: AVAudioSession.Port
```

## Discussion

Typically, this speaker is available only on iPhone devices.

## See Also

### Getting output ports

- [`airPlay`](airplay.md) — An output to an AirPlay device.
- [`bluetoothA2DP`](bluetootha2dp.md) — An output to a Bluetooth A2DP device.
- [`bluetoothLE`](bluetoothle.md) — An output to a Bluetooth Low Energy (LE) device.
- [`builtInSpeaker`](builtinspeaker.md) — An output to the device’s built-in speaker.
- [`HDMI`](hdmi.md) — An output to a High-Definition Multimedia Interface (HDMI) device.
- [`headphones`](headphones.md) — An output to wired headphones.
- [`lineOut`](lineout.md) — A line-level output to the dock connector.
- [`mediaDeviceExtension`](mediadeviceextension.md) — Output to a media device vended through a system-wide extension that the user has installed
