---
title: "entries(from:mode:)"
path: /documentation/swiftui/animationtimelineschedule/entries(from:mode:)
url: https://developer.apple.com/documentation/swiftui/animationtimelineschedule/entries(from:mode:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# entries(from:mode:)

*Instance Method*

Returns entries at the frequency of the animation schedule.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func entries(from start: Date, mode: TimelineScheduleMode) -> AnimationTimelineSchedule.Entries
```

## Discussion

When in `.lowFrequency` mode, return no entries, effectively pausing the animation.
