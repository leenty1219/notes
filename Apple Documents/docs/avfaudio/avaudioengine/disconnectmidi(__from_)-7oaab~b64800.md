---
title: "disconnectMIDI(_:from:)"
path: /documentation/avfaudio/avaudioengine/disconnectmidi(_:from:)-7oaab
url: https://developer.apple.com/documentation/avfaudio/avaudioengine/disconnectmidi(_:from:)-7oaab
kind: method
module: AVFAudio
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+"
---

# disconnectMIDI(_:from:)

*Instance Method*

Removes a MIDI connection between one source node and multiple destination nodes.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+

```swift
func disconnectMIDI(_ sourceNode: AVAudioNode, from destinationNodes: [AVAudioNode])
```

## Parameters

- `sourceNode`: The node with the MIDI output to disconnect.
- `destinationNodes`: A list of nodes with the MIDI input to disconnect.

## See Also

### Managing MIDI nodes

- [`connectMIDI(_:to:format:eventListProvider:)`](connectmidi(__to_format_eventlistprovider_)-8tmk8~073e1c.md)
- [`connectMIDI(_:to:format:eventListProvider:)`](connectmidi(__to_format_eventlistprovider_)-35k1c~47ae78.md)
- [`connectMIDI(_:to:format:eventListBlock:)`](connectmidi(__to_format_eventlistblock_)-73cd1~e39d52.md) — Establishes a MIDI connection between two nodes. *(deprecated)*
- [`connectMIDI(_:to:format:eventListBlock:)`](connectmidi(__to_format_eventlistblock_)-7qtd5~8f4d89.md) — Establishes a MIDI connection between a source node and multiple destination nodes. *(deprecated)*
- [`disconnectMIDI(_:from:)`](disconnectmidi(__from_)-1kssy~08ed65.md) — Removes a MIDI connection between two nodes.
- [`disconnectMIDIInput(_:)`](disconnectmidiinput(__)~96d39e.md) — Disconnects all input MIDI connections from a node.
- [`disconnectMIDIOutput(_:)`](disconnectmidioutput(__)~7a7ccb.md) — Disconnects all output MIDI connections from a node.
- [`connectMIDI(_:to:format:block:)`](connectmidi(__to_format_block_)-3bc13~920976.md) — Establishes a MIDI-only connection between two nodes. *(deprecated)*
- [`connectMIDI(_:to:format:block:)`](connectmidi(__to_format_block_)-666bc~7de741.md) — Establishes a MIDI-only connection between a source node and multiple destination nodes. *(deprecated)*
