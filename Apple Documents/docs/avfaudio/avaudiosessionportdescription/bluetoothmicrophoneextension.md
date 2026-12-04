---
title: "bluetoothMicrophoneExtension"
path: /documentation/avfaudio/avaudiosessionportdescription/bluetoothmicrophoneextension
url: https://developer.apple.com/documentation/avfaudio/avaudiosessionportdescription/bluetoothmicrophoneextension
kind: property
module: AVFAudio
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# bluetoothMicrophoneExtension

*Instance Property*

An optional port extension that describes capabilities relevant to Bluetooth microphone ports.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var bluetoothMicrophoneExtension: AVAudioSessionPortExtensionBluetoothMicrophone? { get }
```

## Discussion

This property is optional and will be `nil` for all ports for which this capability set doesn’t apply.

## See Also

### Accessing the port extension

- [`AVAudioSessionPortExtensionBluetoothMicrophone`](../avaudiosessionportextensionbluetoothmicrophone.md) — An object that describes capabilities of Bluetooth microphone ports.
- [`AVAudioSessionCapability`](../avaudiosessioncapability.md) — Describes whether a specific capability is supported and if that capability is currently enabled
