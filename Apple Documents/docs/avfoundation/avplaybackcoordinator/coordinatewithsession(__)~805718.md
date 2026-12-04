---
title: "coordinateWithSession(_:)"
path: /documentation/avfoundation/avplaybackcoordinator/coordinatewithsession(_:)
url: https://developer.apple.com/documentation/avfoundation/avplaybackcoordinator/coordinatewithsession(_:)
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS"
---

# coordinateWithSession(_:)

*Instance Method*

Begins coordination of a player with a group session.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS

```swift
func coordinateWithSession<T>(_ session: GroupSession<T>) where T : GroupActivity
```

## Parameters

- `session`: The group session with which to coordinate playback.
