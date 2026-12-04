---
title: "connectMIDI(_:to:format:eventListBlock:)"
path: /documentation/avfaudio/avaudioengine/connectmidi(_:to:format:eventlistblock:)-7qtd5
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/connectmidi(_:to:format:eventlistblock:)-7qtd5
kind: method
module: AVFAudio
platforms: "iOS 16.0+ (deprecated 27.0), iPadOS 16.0+ (deprecated 27.0), Mac Catalyst 16.0+ (deprecated 27.0), macOS 13.0+ (deprecated 27.0), tvOS 16.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# connectMIDI(_:to:format:eventListBlock:)

*Instance Method*

Establishes a MIDI connection between a source node and multiple destination nodes.

**Availability:** iOS 16.0+ (deprecated 27.0), iPadOS 16.0+ (deprecated 27.0), Mac Catalyst 16.0+ (deprecated 27.0), macOS 13.0+ (deprecated 27.0), tvOS 16.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
func connectMIDI(_ sourceNode: AVAudioNode, to destinationNodes: [AVAudioNode], format: AVAudioFormat?, eventListBlock tapBlock: AUMIDIEventListBlock? = nil)
```

## Parameters

- `sourceNode`: The source node.
- `destinationNodes`: An array of objects that specify the destination nodes.
- `format`: If not `NULL`, the engine uses this value for the format of the source audio node’s output bus. In all cases, the format of the source node’s output bus has to match with the destination node’s output bus format.
- `tapBlock`: If not `NULL`, the source node’s event list block calls this on the real-time thread. The host can tap the MIDI data of the source node through this block.

## Discussion

Use this to establish a MIDI connection between a source node and multiple destination nodes that have MIDI input capability. This method disconnects any existing MIDI connection that involves the destination node. When making the MIDI connection, this method overwrites the source node’s event list block.

The source node can only be an [`AVAudioUnit`](../avaudiounit.md) node with the type [`kAudioUnitType_MIDIProcessor`](../../audiotoolbox/kaudiounittype_midiprocessor.md). The destination node types can be [`kAudioUnitType_MusicDevice`](../../audiotoolbox/kaudiounittype_musicdevice.md), [`kAudioUnitType_MusicEffect`](../../audiotoolbox/kaudiounittype_musiceffect.md), or [`kAudioUnitType_MIDIProcessor`](../../audiotoolbox/kaudiounittype_midiprocessor.md).

MIDI connections made with this method specify a single destination connection (one-to-one) or  multiple connections (one-to-many), but never many-to-one.

## See Also

### Managing MIDI nodes

- [`connectMIDI(_:to:format:eventListProvider:)`](connectmidi(__to_format_eventlistprovider_)-8tmk8~073e1c.md)
- [`connectMIDI(_:to:format:eventListProvider:)`](connectmidi(__to_format_eventlistprovider_)-35k1c~47ae78.md)
- [`connectMIDI(_:to:format:eventListBlock:)`](connectmidi(__to_format_eventlistblock_)-73cd1~e39d52.md) — Establishes a MIDI connection between two nodes. *(deprecated)*
- [`disconnectMIDI(_:from:)`](disconnectmidi(__from_)-1kssy~08ed65.md) — Removes a MIDI connection between two nodes.
- [`disconnectMIDI(_:from:)`](disconnectmidi(__from_)-7oaab~b64800.md) — Removes a MIDI connection between one source node and multiple destination nodes.
- [`disconnectMIDIInput(_:)`](disconnectmidiinput(__)~96d39e.md) — Disconnects all input MIDI connections from a node.
- [`disconnectMIDIOutput(_:)`](disconnectmidioutput(__)~7a7ccb.md) — Disconnects all output MIDI connections from a node.
- [`connectMIDI(_:to:format:block:)`](connectmidi(__to_format_block_)-3bc13~920976.md) — Establishes a MIDI-only connection between two nodes. *(deprecated)*
- [`connectMIDI(_:to:format:block:)`](connectmidi(__to_format_block_)-666bc~7de741.md) — Establishes a MIDI-only connection between a source node and multiple destination nodes. *(deprecated)*
