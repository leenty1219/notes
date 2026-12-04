---
title: "mVariableFramesInPacket"
path: /documentation/coreaudiotypes/audiostreampacketdescription/mvariableframesinpacket
url: https://developer.apple.com/documentation/coreaudiotypes/audiostreampacketdescription/mvariableframesinpacket
kind: property
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# mVariableFramesInPacket

*Instance Property*

The number of sample frames of data in the packet.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var mVariableFramesInPacket: UInt32
```

## Discussion

For formats with a constant number of frames per packet, this value is `0`.

## See Also

### Inspecting an audio stream packet description

- [`mDataByteSize`](mdatabytesize.md) — The number of bytes in the packet.
- [`mStartOffset`](mstartoffset.md) — The number of bytes from the start of the buffer to the beginning of the packet.
