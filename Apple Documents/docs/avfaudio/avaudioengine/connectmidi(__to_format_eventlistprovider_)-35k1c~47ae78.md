---
title: "connectMIDI(_:to:format:eventListProvider:)"
path: /documentation/avfaudio/avaudioengine/connectmidi(_:to:format:eventlistprovider:)-35k1c
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/connectmidi(_:to:format:eventlistprovider:)-35k1c
kind: method
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# connectMIDI(_:to:format:eventListProvider:)

*Instance Method*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
func connectMIDI(_ sourceNode: AVAudioNode, to destinationNodes: [AVAudioNode], format: AVAudioFormat?, eventListProvider tapBlock: AVMIDIEventListBlock? = nil)
```

## Parameters

- `sourceNode`: The source node.
- `destinationNodes`: An array of AVAudioNodes specifying destination nodes.
- `format`: If non-nil, the format of the source node’s output bus is set to this format. In all cases, the format of the source nodes’ output bus has to match with the destination nodes’ output bus format. Although the output bus of the source is not in use, the format needs to be set in order to be able to use the sample rate for MIDI event timing calculations.
- `tapBlock`: This block is called from the source node’s `AUMIDIOutputEventListBlock` on the realtime thread. The host can tap the MIDI data of the source node through this block.

## Discussion

Establish a MIDI only connection between a source node and multiple destination nodes.

Use this method to establish a MIDI only connection between a source node and multiple destination nodes.

The source node can only be a AVAudioUnit node of type `kAudioUnitType_MIDIProcessor`. The destination node types can be `kAudioUnitType_MusicDevice`, `kAudioUnitType_MusicEffect` or `kAudioUnitType_MIDIProcessor`.

MIDI connections made using this method are either one-to-one (when a single destination connection is specified) or one-to-many (when multiple connections are specified), but never many-to-one.

Note that any pre-existing connection involving the destination will be broken.

Any client installed block on the source node’s audio unit `AUMIDIOutputEventListBlock` will be overwritten when making the MIDI connection.

## See Also

### Managing MIDI nodes

- [`connectMIDI(_:to:format:eventListProvider:)`](connectmidi(__to_format_eventlistprovider_)-8tmk8~073e1c.md)
- [`connectMIDI(_:to:format:eventListBlock:)`](connectmidi(__to_format_eventlistblock_)-73cd1~e39d52.md) — Establishes a MIDI connection between two nodes. *(deprecated)*
- [`connectMIDI(_:to:format:eventListBlock:)`](connectmidi(__to_format_eventlistblock_)-7qtd5~8f4d89.md) — Establishes a MIDI connection between a source node and multiple destination nodes. *(deprecated)*
- [`disconnectMIDI(_:from:)`](disconnectmidi(__from_)-1kssy~08ed65.md) — Removes a MIDI connection between two nodes.
- [`disconnectMIDI(_:from:)`](disconnectmidi(__from_)-7oaab~b64800.md) — Removes a MIDI connection between one source node and multiple destination nodes.
- [`disconnectMIDIInput(_:)`](disconnectmidiinput(__)~96d39e.md) — Disconnects all input MIDI connections from a node.
- [`disconnectMIDIOutput(_:)`](disconnectmidioutput(__)~7a7ccb.md) — Disconnects all output MIDI connections from a node.
- [`connectMIDI(_:to:format:block:)`](connectmidi(__to_format_block_)-3bc13~920976.md) — Establishes a MIDI-only connection between two nodes. *(deprecated)*
- [`connectMIDI(_:to:format:block:)`](connectmidi(__to_format_block_)-666bc~7de741.md) — Establishes a MIDI-only connection between a source node and multiple destination nodes. *(deprecated)*
