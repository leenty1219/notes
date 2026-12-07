---
title: "mDataByteSize"
path: /documentation/coreaudiotypes/audiostreampacketdescription/mdatabytesize
url: https://developer.apple.com/documentation/coreaudiotypes/audiostreampacketdescription/mdatabytesize
kind: property
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# mDataByteSize

*Instance Property*

The number of bytes in the packet.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var mDataByteSize: UInt32
```

## See Also

### Inspecting an audio stream packet description

- [`mStartOffset`](mstartoffset.md) — The number of bytes from the start of the buffer to the beginning of the packet.
- [`mVariableFramesInPacket`](mvariableframesinpacket.md) — The number of sample frames of data in the packet.
