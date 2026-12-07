---
title: "trackIDs"
path: /documentation/avfoundation/avassettrackgroup/trackids
url: https://developer.apple.com/documentation/avfoundation/avassettrackgroup/trackids
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# trackIDs

*Instance Property*

The IDs of the tracks in the group.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var trackIDs: [NSNumber] { get }
```

## Discussion

The value of this property is an array of [`NSNumber`](../../foundation/nsnumber.md) instances used as [`CMPersistentTrackID`](../../coremedia/cmpersistenttrackid.md) values, one for each track in the group.
