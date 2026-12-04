---
title: "removeTap(onBus:)"
path: /documentation/avfaudio/avaudionode/removetap(onbus:)
url: https://developer.apple.com/documentation/avfaudio/avaudionode/removetap(onbus:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeTap(onBus:)

*Instance Method*

Removes an audio tap on a bus you specify.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeTap(onBus bus: AVAudioNodeBus)
```

## Parameters

- `bus`: The node output bus with the tap to remove.

## See Also

### Managing audio taps

- [`installAudioTap(onBus:bufferSize:format:tapProvider:)`](installaudiotap(onbus_buffersize_format_tapprovider_)~8464ab.md) — Install a tap on a bus using a sendable block
- [`installTap(onBus:bufferSize:format:block:)`](installtap(onbus_buffersize_format_block_)~0f7545.md) — Installs an audio tap on a bus you specify to record, monitor, and observe the output of the node. *(deprecated)*
- [`AVAudioNodeTapBlock`](../avaudionodetapblock.md) — The block that receives copies of the output of an audio node.
