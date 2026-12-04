---
title: "mediaDeviceExtension"
path: /documentation/avfaudio/avaudiosession/port/mediadeviceextension
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/port/mediadeviceextension
kind: property
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# mediaDeviceExtension

*Type Property*

Output to a media device vended through a system-wide extension that the user has installed

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
static let mediaDeviceExtension: AVAudioSession.Port
```

## See Also

### Getting output ports

- [`airPlay`](airplay.md) — An output to an AirPlay device.
- [`bluetoothA2DP`](bluetootha2dp.md) — An output to a Bluetooth A2DP device.
- [`bluetoothLE`](bluetoothle.md) — An output to a Bluetooth Low Energy (LE) device.
- [`builtInReceiver`](builtinreceiver.md) — An output to the speaker you hold to your ear when you’re on a phone call.
- [`builtInSpeaker`](builtinspeaker.md) — An output to the device’s built-in speaker.
- [`HDMI`](hdmi.md) — An output to a High-Definition Multimedia Interface (HDMI) device.
- [`headphones`](headphones.md) — An output to wired headphones.
- [`lineOut`](lineout.md) — A line-level output to the dock connector.
