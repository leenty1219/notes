---
title: "AVAudioIONode"
path: /documentation/avfaudio/avaudioionode
url: https://developer.apple.com/documentation/avfaudio/avaudioionode
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioIONode

*Class*

An object that performs audio input or output in the engine.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVAudioIONode
```

## Overview

When rendering to and from an audio device in macOS, [`AVAudioInputNode`](avaudioinputnode.md) and [`AVAudioOutputNode`](avaudiooutputnode.md) communicate with the system’s default input and output devices. In iOS, they communicate with the devices appropriate to the app’s [`AVAudioSession`](avaudiosession.md) category, configurations, and user actions, such as connecting or disconnecting external devices.

In the manual rendering mode, [`AVAudioInputNode`](avaudioinputnode.md) and [`AVAudioOutputNode`](avaudiooutputnode.md) perform the input and output in the engine in response to the client’s request.

## Topics

### Getting the Audio Unit

- [`withAudioUnit(_:)`](avaudioionode/withaudiounit(__)-57kv~2bf098.md) — Provides scoped access to the I/O node’s AudioUnit
- [`withAudioUnit(_:)`](avaudioionode/withaudiounit(__)-6i8ld~aeec2a.md) — Provides scoped access to the I/O node’s AudioUnit
- [`audioUnit`](avaudioionode/audiounit-1bqu3.md) *(deprecated)*
- [`audioUnit`](avaudioionode/audiounit-1caha.md) *(deprecated)*

### Getting the I/O latency

- [`presentationLatency`](avaudioionode/presentationlatency.md) — The presentation or hardware latency, applicable when rendering to or from an audio device.

### Enabling voice processing

- [`setVoiceProcessingEnabled(_:)`](avaudioionode/setvoiceprocessingenabled(__)~4ea285.md) — Enables or disables voice processing on the I/O node.
- [`isVoiceProcessingEnabled`](avaudioionode/isvoiceprocessingenabled.md) — A Boolean value that indicates whether voice processing is in an enabled state.

## Relationships

### Inherits From

- [`AVAudioNode`](avaudionode.md) — An object you use for audio generation, processing, or an I/O block.

### Inherited By

- [`AVAudioInputNode`](avaudioinputnode.md) — An object that connects to the system’s audio input.
- [`AVAudioOutputNode`](avaudiooutputnode.md) — An object that connects to the system’s audio output.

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

### Engine and nodes

- [Using voice processing](using-voice-processing.md) — Add voice-processing capabilities to your app by using audio engine.
- [`AVAudioEngine`](avaudioengine.md) — An object that manages a graph of audio nodes, controls playback, and configures real-time rendering constraints.
- [`AVAudioInputNode`](avaudioinputnode.md) — An object that connects to the system’s audio input.
- [`AVAudioOutputNode`](avaudiooutputnode.md) — An object that connects to the system’s audio output.
- [`AVAudioNode`](avaudionode.md) — An object you use for audio generation, processing, or an I/O block.
