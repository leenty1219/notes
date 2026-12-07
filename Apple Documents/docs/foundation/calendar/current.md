---
title: "current"
path: /documentation/foundation/calendar/current
url: https://developer.apple.com/documentation/foundation/calendar/current
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# current

*Type Property*

The user’s current calendar.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var current: Calendar { get }
```

## Discussion

This calendar does not track changes that the user makes to their preferences.

## See Also

### Getting the User’s Calendar

- [`autoupdatingCurrent`](autoupdatingcurrent.md) — A calendar that tracks changes to user’s preferred calendar.
