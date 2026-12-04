---
title: "addTimer(_:)"
path: /documentation/coremedia/cmtimebase/addtimer(_:)
url: https://developer.apple.com/documentation/coremedia/cmtimebase/addtimer(_:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# addTimer(_:)

*Instance Method*

Adds the timer dispatch source to the list of timers the timebase manages.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func addTimer<T>(_ timer: T) throws where T : DispatchSourceTimer
```

## See Also

### Adding and Removing Timers

- [`addTimer(_:on:)`](addtimer(__on_)~496f84.md) — Adds the timer to the list of timers the timebase manages.
- [`removeTimer(_:)`](removetimer(__)-4f6re~f11bf9.md) — Removes the timer from the list of timers the timebase manages.
- [`removeTimer(_:)`](removetimer(__)-448o2~bf0151.md) — Removes the timer dispatch source from the list of timers the timebase manages.
