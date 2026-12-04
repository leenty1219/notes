---
title: "AVAudioSessionPortExtensionBluetoothMicrophone"
path: /documentation/avfaudio/avaudiosessionportextensionbluetoothmicrophone
url: https://developer.apple.com/documentation/avfaudio/avaudiosessionportextensionbluetoothmicrophone
kind: class
module: AVFAudio
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# AVAudioSessionPortExtensionBluetoothMicrophone

*Class*

An object that describes capabilities of Bluetooth microphone ports.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
class AVAudioSessionPortExtensionBluetoothMicrophone
```

## Topics

### Inspecting the port extension

- [`farFieldCapture`](avaudiosessionportextensionbluetoothmicrophone/farfieldcapture.md) — Describes whether this port supports far-field input capture.
- [`highQualityRecording`](avaudiosessionportextensionbluetoothmicrophone/highqualityrecording.md) — Describes whether this port supports Bluetooth high-quality recording.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the port extension

- [`bluetoothMicrophoneExtension`](avaudiosessionportdescription/bluetoothmicrophoneextension.md) — An optional port extension that describes capabilities relevant to Bluetooth microphone ports.
- [`AVAudioSessionCapability`](avaudiosessioncapability.md) — Describes whether a specific capability is supported and if that capability is currently enabled
