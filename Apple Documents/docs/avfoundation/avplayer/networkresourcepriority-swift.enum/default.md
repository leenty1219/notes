---
title: "AVPlayer.NetworkResourcePriority.default"
path: /documentation/avfoundation/avplayer/networkresourcepriority-swift.enum/default
url: https://developer.apple.com/documentation/avfoundation/avplayer/networkresourcepriority-swift.enum/default
kind: case
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# AVPlayer.NetworkResourcePriority.default

*Case*

The default priority level given to a player for loading network resources. Use this when the player requires an optimal level of network resources and streaming in high-quality resolution is ideal. Players with AVPlayerNetworkResourcePriorityHigh will take precedence over this player. This player will take precedence over players with AVPlayerNetworkResourcePriorityLow.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
case `default`
```

## See Also

### Priorities

- [`AVPlayer.NetworkResourcePriority.high`](high.md) — Indicates a high priority level for loading network resources. Use this when the player requires a high level of network resources and streaming in high-quality resolution is crucial. This player will take precedence over other lower pri...
- [`AVPlayer.NetworkResourcePriority.low`](low.md) — Indicates a low priority level for loading network resources. Use this when the player requires minimal network bandwidth and streaming in high-quality resolution is not crucial. Other players with higher priority will take precedence ov...
