---
title: "nowPlayingInfo"
path: /documentation/avfoundation/avplayeritem/nowplayinginfo
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/nowplayinginfo
kind: property
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, tvOS 16.0+, visionOS 1.0+"
---

# nowPlayingInfo

*Instance Property*

The current now playing information for the player item.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, tvOS 16.0+, visionOS 1.0+

```swift
var nowPlayingInfo: [String : Any]? { get set }
```

## Discussion

Setting this value to `nil` clears the player item’s now playing information.
