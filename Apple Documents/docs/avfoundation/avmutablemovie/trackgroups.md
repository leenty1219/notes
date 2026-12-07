---
title: "trackGroups"
path: /documentation/avfoundation/avmutablemovie/trackgroups
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/trackgroups
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+, watchOS 1.0+"
---

# trackGroups

*Instance Property*

The track groups an asset contains.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+, watchOS 1.0+

```swift
var trackGroups: [AVAssetTrackGroup] { get }
```

## Discussion

This value is an empty array if the composition has no track groups.
