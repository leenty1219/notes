---
title: "init(position:hostTime:rate:)"
path: /documentation/avkit/avplaybackuserinterfaceplaybackposition/init(position:hosttime:rate:)
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfaceplaybackposition/init(position:hosttime:rate:)
kind: init
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# init(position:hostTime:rate:)

*Initializer*

Creates a new playback position snapshot.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
init(position: CMTime, hostTime: CMTime, rate: Float)
```

## Parameters

- `position`: The playback position at `hostTime`.
- `hostTime`: The mach host time at which `position` was accurate.
- `rate`: The rate of position advancement at the time of the snapshot.

## Return Value

A new playback position snapshot.
