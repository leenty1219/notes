---
title: "AVAudioRoutingArbiter"
path: /documentation/avfaudio/avaudioroutingarbiter
url: https://developer.apple.com/documentation/avfaudio/avaudioroutingarbiter
kind: class
module: AVFAudio
platforms: "macOS 11.0+"
---

# AVAudioRoutingArbiter

*Class*

An object for configuring macOS apps to participate in AirPods Automatic Switching.

**Availability:** macOS 11.0+

```swift
class AVAudioRoutingArbiter
```

## Overview

AirPods Automatic Switching is a feature of Apple operating systems that intelligently connects wireless headphones to the most appropriate audio device in a multidevice environment. For example, if a user plays a movie on iPad, and then locks the device and starts playing music on iPhone, the system automatically switches the source audio device from iPad to iPhone.

iOS apps automatically participate in AirPods Automatic Switching. To enable your macOS app to participate in this behavior, use `AVAudioRoutingArbiter` to indicate when your app starts and finishes playing or recording audio. For example, a Voice over IP (VoIP) app might request arbitration before starting a call, and when the arbitration completes, begin the VoIP session. Likewise, when the call ends, the app would end the VoIP session and leave arbitration.

```swift
func startCall() {
    let arbiter = AVAudioRoutingArbiter.shared
    arbiter.begin(category: .playAndRecordVoice) { deviceChanged, error in
        // Start VoIP session.
    }
}

func endCall() {
    // End VoIP session.
    AVAudioRoutingArbiter.shared.leave()
}
```

> **Important**
>
>  Only certain Apple and Beats wireless headsets support this feature.

## Topics

### Creating a routing arbiter

- [`shared`](avaudioroutingarbiter/shared.md) — The shared routing arbiter object.

### Joining AirPods automatic switching

- [`begin(category:completionHandler:)`](avaudioroutingarbiter/begin(category_completionhandler_)~226b0f.md) — Begins routing arbitration to take ownership of a nearby Bluetooth audio route.
- [`AVAudioRoutingArbiter.Category`](avaudioroutingarbiter/category.md) — Categories that describe the general nature of your app’s audio use.
- [`leave()`](avaudioroutingarbiter/leave().md) — Stops an app’s participation in audio routing arbitration.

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
- [`AVAudioApplication`](avaudioapplication.md) — An object that manages one or more audio sessions that belong to an app.
