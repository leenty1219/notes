---
title: "setTimerToFireImmediately(_:)"
path: /documentation/coremedia/cmtimebase/settimertofireimmediately(_:)-4903g
url: https://developer.apple.com/documentation/coremedia/cmtimebase/settimertofireimmediately(_:)-4903g
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# setTimerToFireImmediately(_:)

*Instance Method*

Sets the timer dispatch source to fire immediately once, overriding any previous calls.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func setTimerToFireImmediately<T>(_ timer: T) throws where T : DispatchSourceTimer
```

## See Also

### Setting Timers

- [`setTimerNextFireTime(_:fireTime:)`](settimernextfiretime(__firetime_)-13hjt~76b481.md) — Sets the time on the timebase’s timeline at which the timer should fire next.
- [`setTimerNextFireTime(_:fireTime:)`](settimernextfiretime(__firetime_)-2yvaa~735ea5.md) — Sets the time on the timebase’s timeline at which the timer dispatch source should fire next.
- [`setTimerToFireImmediately(_:)`](settimertofireimmediately(__)-9t3wi~c60940.md) — Sets the timer to fire immediately once, overriding any previous calls.
