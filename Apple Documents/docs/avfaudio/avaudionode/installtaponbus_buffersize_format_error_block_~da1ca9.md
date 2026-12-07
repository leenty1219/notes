---
title: "installTapOnBus:bufferSize:format:error:block:"
path: /documentation/avfaudio/avaudionode/installtaponbus:buffersize:format:error:block:
url: https://developer.apple.com/documentation/avfaudio/avaudionode/installtaponbus:buffersize:format:error:block:
kind: method
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# installTapOnBus:bufferSize:format:error:block:

*Instance Method*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```occ
- (BOOL) installTapOnBus:(AVAudioNodeBus) bus bufferSize:(AVAudioFrameCount) bufferSize format:(AVAudioFormat *) format error:(NSError **) outError block:(AVAudioNodeTapBlock) tapBlock;
```

## Parameters

- `bus`: The node output bus to which to attach the tap
- `bufferSize`: The requested size of the incoming buffers in sample frames. Supported range is [100, 400] ms.
- `format`: If non-nil, attempts to apply this as the format of the specified output bus. This should only be done when attaching to an output bus which is not connected to another node; an error will result otherwise. The tap and connection formats (if non-nil) on the specified bus should be identical. Otherwise, the latter operation will override any previously set format.
- `outError`: On exit, if an error occurs, a description of the error.
- `tapBlock`: A block to be called with audio buffers.

## Return Value

YES for success.

## Discussion

Create a “tap” to record/monitor/observe the output of the node.

Only one tap may be installed on any bus. Taps may be safely installed and removed while the engine is running.

Note that if you have a tap installed on AVAudioOutputNode, there could be a mismatch between the tap buffer format and AVAudioOutputNode’s output format, depending on the underlying physical device. Hence, instead of tapping the AVAudioOutputNode, it is advised to tap the node connected to it.

E.g. to capture audio from input node:

## See Also

### Managing audio taps

- [`installTap(onBus:bufferSize:format:block:)`](installtap(onbus_buffersize_format_block_)~0f7545.md) — Installs an audio tap on a bus you specify to record, monitor, and observe the output of the node. *(deprecated)*
- [`removeTap(onBus:)`](removetap(onbus_)~9b5309.md) — Removes an audio tap on a bus you specify.
- [`AVAudioNodeTapBlock`](../avaudionodetapblock.md) — The block that receives copies of the output of an audio node.
