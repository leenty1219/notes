---
title: "connectMIDI(_:to:format:block:)"
path: /documentation/avfaudio/avaudioengine/connectmidi(_:to:format:block:)-666bc
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/connectmidi(_:to:format:block:)-666bc
kind: method
module: AVFAudio
platforms: "iOS 13.0+ (deprecated 16.0), iPadOS 13.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.14+ (deprecated 13.0), tvOS 12.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0)"
---

# connectMIDI(_:to:format:block:)

*Instance Method*

Establishes a MIDI-only connection between a source node and multiple destination nodes.

**Availability:** iOS 13.0+ (deprecated 16.0), iPadOS 13.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.14+ (deprecated 13.0), tvOS 12.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0)

```swift
func connectMIDI(_ sourceNode: AVAudioNode, to destinationNodes: [AVAudioNode], format: AVAudioFormat?, block tapBlock: AUMIDIOutputEventBlock? = nil)
```

## Parameters

- `sourceNode`: The source node.
- `destinationNodes`: An array of [`AVAudioNode`](../avaudionode.md) objects that specify destination nodes.
- `format`: If not `NULL`, the engine uses this value for the format of the source audio node’s output bus. In all cases, the format of the source node’s output bus has to match with the destination node’s output bus format.
- `tapBlock`: If not `NULL`, the source node’s [`AUMIDIOutputEventBlock`](../../audiotoolbox/aumidioutputeventblock.md) calls this block on the real-time thread. The host can tap the MIDI data of the source node through this block.

## See Also

### Managing MIDI nodes

- [`connectMIDI(_:to:format:eventListProvider:)`](connectmidi(__to_format_eventlistprovider_)-8tmk8~073e1c.md)
- [`connectMIDI(_:to:format:eventListProvider:)`](connectmidi(__to_format_eventlistprovider_)-35k1c~47ae78.md)
- [`connectMIDI(_:to:format:eventListBlock:)`](connectmidi(__to_format_eventlistblock_)-73cd1~e39d52.md) — Establishes a MIDI connection between two nodes. *(deprecated)*
- [`connectMIDI(_:to:format:eventListBlock:)`](connectmidi(__to_format_eventlistblock_)-7qtd5~8f4d89.md) — Establishes a MIDI connection between a source node and multiple destination nodes. *(deprecated)*
- [`disconnectMIDI(_:from:)`](disconnectmidi(__from_)-1kssy~08ed65.md) — Removes a MIDI connection between two nodes.
- [`disconnectMIDI(_:from:)`](disconnectmidi(__from_)-7oaab~b64800.md) — Removes a MIDI connection between one source node and multiple destination nodes.
- [`disconnectMIDIInput(_:)`](disconnectmidiinput(__)~96d39e.md) — Disconnects all input MIDI connections from a node.
- [`disconnectMIDIOutput(_:)`](disconnectmidioutput(__)~7a7ccb.md) — Disconnects all output MIDI connections from a node.
- [`connectMIDI(_:to:format:block:)`](connectmidi(__to_format_block_)-3bc13~920976.md) — Establishes a MIDI-only connection between two nodes. *(deprecated)*
