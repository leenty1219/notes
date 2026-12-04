---
title: "AVAudioNodeTapBlock"
path: /documentation/avfaudio/avaudionodetapblock
url: https://developer.apple.com/documentation/avfaudio/avaudionodetapblock
kind: typealias
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVAudioNodeTapBlock

*Type Alias*

The block that receives copies of the output of an audio node.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias AVAudioNodeTapBlock = (AVAudioPCMBuffer, AVAudioTime) -> Void
```

## Parameters

- `buffer`: A buffer of audio the system captures from the output of an audio node`.`
- `when`: The time the system captures the buffer.

## Discussion

> **Important**
>
>  The framework may invoke this callback on a thread other than the main thread.

## See Also

### Managing audio taps

- [`installAudioTap(onBus:bufferSize:format:tapProvider:)`](avaudionode/installaudiotap(onbus_buffersize_format_tapprovider_)~8464ab.md) — Install a tap on a bus using a sendable block
- [`installTap(onBus:bufferSize:format:block:)`](avaudionode/installtap(onbus_buffersize_format_block_)~0f7545.md) — Installs an audio tap on a bus you specify to record, monitor, and observe the output of the node. *(deprecated)*
- [`removeTap(onBus:)`](avaudionode/removetap(onbus_)~9b5309.md) — Removes an audio tap on a bus you specify.
