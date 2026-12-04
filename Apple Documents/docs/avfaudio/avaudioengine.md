---
title: "AVAudioEngine"
path: /documentation/avfaudio/avaudioengine
url: https://developer.apple.com/documentation/avfaudio/avaudioengine
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioEngine

*Class*

An object that manages a graph of audio nodes, controls playback, and configures real-time rendering constraints.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVAudioEngine
```

## Mentioned in

- [Routing audio to specific devices in multidevice sessions](routing-audio-to-specific-devices-in-multidevice-sessions.md)

## Overview

An audio engine object contains a group of [`AVAudioNode`](avaudionode.md) instances that you attach to form an audio processing chain.

![A flow diagram that shows an app using an audio engine in a real time context. The audio flows from the source file in the app to a player node, a mixer node, and an output node before reaching the device’s speaker or connected headphones.](https://developer.apple.com/images/com.apple.avfaudio/media-3901205@2x.png)

You can connect, disconnect, and remove audio nodes during runtime with minor limitations. Removing an audio node that has differing channel counts, or that’s a mixer, can break the graph. Reconnect audio nodes only when they’re upstream of a mixer.

By default, Audio Engine renders to a connected audio device in real time. You can configure the engine to operate in manual rendering mode when you need to render at, or faster than, real time. In that mode, the engine disconnects from audio devices and your app drives the rendering.

### Create an engine for audio file playback

To play an audio file, you create an [`AVAudioFile`](avaudiofile.md) with a file that’s open for reading. Create an audio engine object and an [`AVAudioPlayerNode`](avaudioplayernode.md) instance, and then attach the player node to the engine. Next, connect the player node to the audio engine’s output node. The engine performs audio output through an output node, which is a singleton that the engine creates the first time you access it.

```swift
let audioFile = /* An AVAudioFile instance that points to file that's open for reading. */
let audioEngine = AVAudioEngine()
let playerNode = AVAudioPlayerNode()

// Attach the player node to the audio engine.
audioEngine.attach(playerNode)

// Connect the player node to the output node.
audioEngine.connect(playerNode, 
                    to: audioEngine.outputNode, 
                    format: audioFile.processingFormat)
```

Then schedule the audio file for full playback. The callback notifies your app when playback completes.

```swift
playerNode.scheduleFile(audioFile, 
                        at: nil, 
                        completionCallbackType: .dataPlayedBack) { _ in
    /* Handle any work that's necessary after playback. */
}
```

Before you play the audio, start the engine.

```swift
do {
    try audioEngine.start()
    playerNode.play()
} catch {
    /* Handle the error. */
}
```

When you’re done, stop the player and the engine.

```swift
playerNode.stop()
audioEngine.stop()
```

## Topics

### Creating an audio engine

- [`init()`](avaudioengine/init().md) — Creates an audio engine instance for rendering in real time.

### Attaching and detaching audio nodes

- [`attach(_:)`](avaudioengine/attach(__)~c9002a.md) — Attaches an audio node to the audio engine.
- [`detach(_:)`](avaudioengine/detach(__)~fd2d14.md) — Detaches an audio node from the audio engine.
- [`attachedNodes`](avaudioengine/attachednodes.md) — A read-only set that contains the nodes you attach to the audio engine.

### Accessing the built-in nodes

- [`inputNode`](avaudioengine/inputnode.md) — The audio engine’s singleton input audio node.
- [`outputNode`](avaudioengine/outputnode.md) — The audio engine’s singleton output audio node.
- [`mainMixerNode`](avaudioengine/mainmixernode.md) — The audio engine’s optional singleton main mixer node.

### Connecting and disconnecting audio nodes

- [`connectNode(_:to:format:)`](avaudioengine/connectnode(__to_format_)~4b817c.md)
- [`connectNode(_:to:fromBus:toBus:format:)`](avaudioengine/connectnode(__to_frombus_tobus_format_)~bf95bf.md)
- [`connectNode(_:to:fromBus:format:)`](avaudioengine/connectnode(__to_frombus_format_)~00847d.md)
- [`connect(_:to:format:)`](avaudioengine/connect(__to_format_)~03ef3c.md) — Establishes a connection between two nodes. *(deprecated)*
- [`connect(_:to:fromBus:toBus:format:)`](avaudioengine/connect(__to_frombus_tobus_format_)~441001.md) — Establishes a connection between two nodes, specifying the input and output busses. *(deprecated)*
- [`disconnectNodeInput(_:)`](avaudioengine/disconnectnodeinput(__)~4c0b9f.md) — Removes all input connections of the node.
- [`disconnectNodeInput(_:bus:)`](avaudioengine/disconnectnodeinput(__bus_)~3487d9.md) — Removes the input connection of a node on the specified bus.
- [`disconnectNodeOutput(_:)`](avaudioengine/disconnectnodeoutput(__)~246cd1.md) — Removes all output connections of a node.
- [`disconnectNodeOutput(_:bus:)`](avaudioengine/disconnectnodeoutput(__bus_)~6110fb.md) — Removes the output connection of a node on the specified bus.

### Managing MIDI nodes

- [`connectMIDI(_:to:format:eventListProvider:)`](avaudioengine/connectmidi(__to_format_eventlistprovider_)-8tmk8~073e1c.md)
- [`connectMIDI(_:to:format:eventListProvider:)`](avaudioengine/connectmidi(__to_format_eventlistprovider_)-35k1c~47ae78.md)
- [`connectMIDI(_:to:format:eventListBlock:)`](avaudioengine/connectmidi(__to_format_eventlistblock_)-73cd1~e39d52.md) — Establishes a MIDI connection between two nodes. *(deprecated)*
- [`connectMIDI(_:to:format:eventListBlock:)`](avaudioengine/connectmidi(__to_format_eventlistblock_)-7qtd5~8f4d89.md) — Establishes a MIDI connection between a source node and multiple destination nodes. *(deprecated)*
- [`disconnectMIDI(_:from:)`](avaudioengine/disconnectmidi(__from_)-1kssy~08ed65.md) — Removes a MIDI connection between two nodes.
- [`disconnectMIDI(_:from:)`](avaudioengine/disconnectmidi(__from_)-7oaab~b64800.md) — Removes a MIDI connection between one source node and multiple destination nodes.
- [`disconnectMIDIInput(_:)`](avaudioengine/disconnectmidiinput(__)~96d39e.md) — Disconnects all input MIDI connections from a node.
- [`disconnectMIDIOutput(_:)`](avaudioengine/disconnectmidioutput(__)~7a7ccb.md) — Disconnects all output MIDI connections from a node.
- [`connectMIDI(_:to:format:block:)`](avaudioengine/connectmidi(__to_format_block_)-3bc13~920976.md) — Establishes a MIDI-only connection between two nodes. *(deprecated)*
- [`connectMIDI(_:to:format:block:)`](avaudioengine/connectmidi(__to_format_block_)-666bc~7de741.md) — Establishes a MIDI-only connection between a source node and multiple destination nodes. *(deprecated)*

### Playing audio

- [`prepare()`](avaudioengine/prepare().md) — Prepares the audio engine for starting.
- [`start()`](avaudioengine/start().md) — Starts the audio engine.
- [`isRunning`](avaudioengine/isrunning.md) — A Boolean value that indicates whether the audio engine is running.
- [`pause()`](avaudioengine/pause().md) — Pauses the audio engine.
- [`stop()`](avaudioengine/stop().md) — Stops the audio engine and releases any previously prepared resources.
- [`reset()`](avaudioengine/reset().md) — Resets all audio nodes in the audio engine.
- [`withMusicSequence(_:)`](avaudioengine/withmusicsequence(__)~5471f8.md) — Provides scoped access to the AVAudioEngine’s MusicSequence
- [`musicSequence`](avaudioengine/musicsequence-1z47z.md) *(deprecated)*

### Rendering audio manually

- [`enableManualRenderingMode(_:format:maximumFrameCount:)`](avaudioengine/enablemanualrenderingmode(__format_maximumframecount_)~b9631f.md) — Sets the engine to operate in manual rendering mode with the render format and maximum frame count you specify.
- [`AVAudioEngineManualRenderingMode`](avaudioenginemanualrenderingmode.md) — The two modes for manual rendering.
- [`disableManualRenderingMode()`](avaudioengine/disablemanualrenderingmode().md) — Sets the engine to render to or from an audio device.
- [`renderOffline(_:to:)`](avaudioengine/renderoffline(__to_)~4eb48f.md) — Makes a render call to the engine operating in the offline manual rendering mode.
- [`AVAudioEngineManualRenderingStatus`](avaudioenginemanualrenderingstatus.md) — Status codes that return from the render call to the engine operating in manual rendering mode.
- [`AVAudioEngineManualRenderingError`](avaudioenginemanualrenderingerror.md) — Constants that describe error codes that the framework returns from manual rendering mode methods.

### Getting manual rendering properties

- [`AVAudioEngineManualRenderingBlock`](avaudioenginemanualrenderingblock.md) — The type that represents a block that renders the engine when operating in manual rendering mode.
- [`manualRenderingBlock`](avaudioengine/manualrenderingblock.md) — The block that renders the engine when operating in manual rendering mode.
- [`manualRenderingFormat`](avaudioengine/manualrenderingformat.md) — The render format of the engine in manual rendering mode.
- [`manualRenderingMaximumFrameCount`](avaudioengine/manualrenderingmaximumframecount.md) — The maximum number of PCM sample frames the engine produces in any single render call in manual rendering mode.
- [`manualRenderingMode`](avaudioengine/manualrenderingmode.md) — The manual rendering mode configured on the engine.
- [`manualRenderingSampleTime`](avaudioengine/manualrenderingsampletime.md) — An indication of where the engine is on its render timeline in manual rendering mode.
- [`isAutoShutdownEnabled`](avaudioengine/isautoshutdownenabled.md) — A Boolean value that indicates whether autoshutdown is in an enabled state.
- [`isInManualRenderingMode`](avaudioengine/isinmanualrenderingmode.md) — A Boolean value that indicates whether the engine is operating in manual rendering mode.

### Using connection points

- [`AVAudioConnectionPoint`](avaudioconnectionpoint.md) — A representation of either a source or destination connection point in the audio engine.
- [`connect(_:to:fromBus:format:)`](avaudioengine/connect(__to_frombus_format_)~4108d5.md) — Establishes a connection between a source node and multiple destination nodes. *(deprecated)*
- [`inputConnectionPoint(for:inputBus:)`](avaudioengine/inputconnectionpoint(for_inputbus_)~05bcb7.md) — Returns connection information about a node’s input bus.
- [`outputConnectionPoints(for:outputBus:)`](avaudioengine/outputconnectionpoints(for_outputbus_)~71d539.md) — Returns connection information about a node’s output bus.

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

### Engine and nodes

- [Using voice processing](using-voice-processing.md) — Add voice-processing capabilities to your app by using audio engine.
- [`AVAudioInputNode`](avaudioinputnode.md) — An object that connects to the system’s audio input.
- [`AVAudioOutputNode`](avaudiooutputnode.md) — An object that connects to the system’s audio output.
- [`AVAudioIONode`](avaudioionode.md) — An object that performs audio input or output in the engine.
- [`AVAudioNode`](avaudionode.md) — An object you use for audio generation, processing, or an I/O block.
