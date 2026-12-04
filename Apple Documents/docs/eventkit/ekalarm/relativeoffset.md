---
title: "relativeOffset"
path: /documentation/eventkit/ekalarm/relativeoffset
url: https://developer.apple.com/documentation/eventkit/ekalarm/relativeoffset
kind: property
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# relativeOffset

*Instance Property*

The offset from the start of an event, at which the alarm fires.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var relativeOffset: TimeInterval { get set }
```

## Discussion

If you set this value for an absolute alarm, it loses its absolute date and becomes a relative offset alarm.

## See Also

### Accessing Alarm Dates

- [`absoluteDate`](absolutedate.md) — The absolute date for the alarm.
