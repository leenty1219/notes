---
title: "currentTime"
path: /documentation/avfoundation/avplayeritemintegratedtimeline/currenttime
url: https://developer.apple.com/documentation/avfoundation/avplayeritemintegratedtimeline/currenttime
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# currentTime

*Instance Property*

The current time on the integrated timeline.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
var currentTime: CMTime { get }
```

## Discussion

During playback of interstitial events that occupy a single point, this value doesn’t change.

## See Also

### Inspecting the time and date

- [`currentDate`](currentdate.md) — The current date of playback.
