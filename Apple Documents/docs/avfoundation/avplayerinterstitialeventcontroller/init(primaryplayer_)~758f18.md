---
title: "init(primaryPlayer:)"
path: /documentation/avfoundation/avplayerinterstitialeventcontroller/init(primaryplayer:)
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialeventcontroller/init(primaryplayer:)
kind: init
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(primaryPlayer:)

*Initializer*

Creates an event controller with a player item.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(primaryPlayer: AVPlayer)
```

## Parameters

- `primaryPlayer`: A player that plays primary content. The system raises an exception you specify an interstitial player for this argument.
