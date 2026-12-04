---
title: "trackGroups"
path: /documentation/avfoundation/avpartialasyncproperty/trackgroups
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/trackgroups
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# trackGroups

*Type Property*

The track groups an asset contains.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var trackGroups: AVAsyncProperty<Root, [AVAssetTrackGroup]> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

The value is an empty array if the asset has no track groups.
