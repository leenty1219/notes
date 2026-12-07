---
title: "AVAudioApplication"
path: /documentation/avfaudio/avaudioapplication
url: https://developer.apple.com/documentation/avfaudio/avaudioapplication
kind: class
module: AVFAudio
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# AVAudioApplication

*Class*

An object that manages one or more audio sessions that belong to an app.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
class AVAudioApplication
```

## Overview

Access the shared audio application instance to control app-level audio operations, such as requesting microphone permission and controlling audio input muting.

## Topics

### Accessing the shared instance

- [`shared`](avaudioapplication/shared.md) — Accesses the shared audio application instance.

### Requesting audio recording permission

- [`requestRecordPermission(completionHandler:)`](avaudioapplication/requestrecordpermission(completionhandler_)~489c69.md) — Determines whether the app has permission to record audio.
- [`recordPermission`](avaudioapplication/recordpermission-swift.property.md) — The app’s permission to record audio.
- [`AVAudioApplication.recordPermission`](avaudioapplication/recordpermission-swift.enum.md) — Constants that indicate the app’s permission to record audio.

### Managing microphone injection permission

- [`requestMicrophoneInjectionPermission(completionHandler:)`](avaudioapplication/requestmicrophoneinjectionpermission(completionhandler_)~6322b7.md) — Requests the app’s permission to add audio to calls.
- [`microphoneInjectionPermission`](avaudioapplication/microphoneinjectionpermission-swift.property.md) — A value that indicates an app’s permission to add audio to calls.
- [`AVAudioApplication.MicrophoneInjectionPermission`](avaudioapplication/microphoneinjectionpermission-swift.enum.md) — Constants that indicate an app’s permission to add audio to calls.

### Managing audio input mute state

- [`isInputMuted`](avaudioapplication/isinputmuted.md) — A Boolean value that indicates whether the app’s audio input is in a muted state.
- [`setInputMuted(_:)`](avaudioapplication/setinputmuted(__)~8d5222.md) — Sets a Boolean value that indicates whether the app’s audio input is in a muted state.
- [`inputMuteStateChangeNotification`](avaudioapplication/inputmutestatechangenotification.md) — A notification the system posts when the app’s audio input mute state changes.
- [`setInputMuteStateChangeHandler(_:)`](avaudioapplication/setinputmutestatechangehandler(__)~89a614.md) — Sets a callback to handle changes to application-level audio muting states.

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

### System audio

- [Handling audio interruptions](handling-audio-interruptions.md) — Observe audio session notifications to ensure that your app responds appropriately to interruptions.
- [Responding to audio route changes](responding-to-audio-route-changes.md) — Observe audio session notifications to ensure that your app responds appropriately to route changes.
- [Routing audio to specific devices in multidevice sessions](routing-audio-to-specific-devices-in-multidevice-sessions.md) — Map audio channels to specific devices in multiroute sessions for recording and playback.
- [Adding synthesized speech to calls](adding-synthesized-speech-to-calls.md) — Provide a more accessible experience by adding your app’s audio to a call.
- [Capturing stereo audio from built-In microphones](capturing-stereo-audio-from-built-in-microphones.md) — Configure an iOS device’s built-in microphones to add stereo recording capabilities to your app.
- [`AVAudioSession`](avaudiosession.md) — An object that communicates to the system how you intend to use audio in your app.
- [`AVAudioRoutingArbiter`](avaudioroutingarbiter.md) — An object for configuring macOS apps to participate in AirPods Automatic Switching.
