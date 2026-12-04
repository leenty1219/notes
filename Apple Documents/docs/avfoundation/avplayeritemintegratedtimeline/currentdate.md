---
title: "currentDate"
path: /documentation/avfoundation/avplayeritemintegratedtimeline/currentdate
url: https://developer.apple.com/documentation/avfoundation/avplayeritemintegratedtimeline/currentdate
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# currentDate

*Instance Property*

The current date of playback.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
var currentDate: Date? { get }
```

## Discussion

This value is `nil` if playback doesn’t map to a date.

## See Also

### Inspecting the time and date

- [`currentTime`](currenttime.md) — The current time on the integrated timeline.
