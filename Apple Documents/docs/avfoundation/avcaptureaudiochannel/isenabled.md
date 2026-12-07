---
title: "isEnabled"
path: /documentation/avfoundation/avcaptureaudiochannel/isenabled
url: https://developer.apple.com/documentation/avfoundation/avcaptureaudiochannel/isenabled
kind: property
module: AVFoundation
platforms: "macOS 10.7+"
---

# isEnabled

*Instance Property*

A Boolean value that indicates whether the channel is in an enabled state.

**Availability:** macOS 10.7+

```swift
var isEnabled: Bool { get set }
```

## Discussion

By default, a connection enables all audio channels that it exposes. You can set this value to [`false`](../../swift/false.md) to stop the flow of data for a particular channel.

## See Also

### Configuring a channel

- [`volume`](volume.md) — The current volume (gain) of the channel.
