---
title: "installTap(onBus:bufferSize:format:block:)"
path: /documentation/avfaudio/avaudionode/installtap(onbus:buffersize:format:block:)
url: https://developer.apple.com/documentation/avfaudio/avaudionode/installtap(onbus:buffersize:format:block:)
kind: method
module: AVFAudio
platforms: "iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# installTap(onBus:bufferSize:format:block:)

*Instance Method*

Installs an audio tap on a bus you specify to record, monitor, and observe the output of the node.

**Availability:** iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
func installTap(onBus bus: AVAudioNodeBus, bufferSize: AVAudioFrameCount, format: AVAudioFormat?, block tapBlock: @escaping AVAudioNodeTapBlock)
```

## Parameters

- `bus`: The output bus to attach the tap to.
- `bufferSize`: The size of the incoming buffers. The implementation may choose another size.
- `format`: If non-`nil`, the framework applies this format to the output bus you specify. An error occurs when attaching to an output bus that’s already in a connected state. The tap and connection formats (if non-`nil`) on the bus need to be identical. Otherwise, the latter operation overrides the previous format.

  For `AVAudioOutputNode`, you must specify the tap format as `nil`.
- `tapBlock`: A block the framework calls with audio buffers.

## Discussion

You can install and remove taps while the engine is in a running state. You can install only one tap on any bus.

```objc
AVAudioEngine *engine = [[AVAudioEngine alloc] init];
AVAudioInputNode *input = [engine inputNode];
AVAudioFormat *format = [input outputFormatForBus: 0];
[input installTapOnBus: 0 bufferSize: 8192 format: format block: ^(AVAudioPCMBuffer *buf, AVAudioTime *when) {
// __'__buf' contains captured audio from the node at time 'when'
}];
....
// start engine
```

> **Important**
>
>  The framework may invoke the `tapBlock` on a thread other than the main thread.

## See Also

### Managing audio taps

- [`installAudioTap(onBus:bufferSize:format:tapProvider:)`](installaudiotap(onbus_buffersize_format_tapprovider_)~8464ab.md) — Install a tap on a bus using a sendable block
- [`removeTap(onBus:)`](removetap(onbus_)~9b5309.md) — Removes an audio tap on a bus you specify.
- [`AVAudioNodeTapBlock`](../avaudionodetapblock.md) — The block that receives copies of the output of an audio node.
