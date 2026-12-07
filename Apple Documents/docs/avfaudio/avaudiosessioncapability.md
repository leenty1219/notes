---
title: "AVAudioSessionCapability"
path: /documentation/avfaudio/avaudiosessioncapability
url: https://developer.apple.com/documentation/avfaudio/avaudiosessioncapability
kind: class
module: AVFAudio
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# AVAudioSessionCapability

*Class*

Describes whether a specific capability is supported and if that capability is currently enabled

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
class AVAudioSessionCapability
```

## Topics

### Inspecting a capability

- [`isEnabled`](avaudiosessioncapability/isenabled.md) — A Boolean value that indicates whether the capability is enabled.
- [`isSupported`](avaudiosessioncapability/issupported.md) — A Boolean value that indicates whether the capability is supported.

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
- [`AVAudioSessionPortExtensionBluetoothMicrophone`](avaudiosessionportextensionbluetoothmicrophone.md) — An object that describes capabilities of Bluetooth microphone ports.
