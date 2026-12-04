---
title: "setTimerNextFireTime(_:fireTime:)"
path: /documentation/coremedia/cmtimebase/settimernextfiretime(_:firetime:)-2yvaa
url: https://developer.apple.com/documentation/coremedia/cmtimebase/settimernextfiretime(_:firetime:)-2yvaa
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# setTimerNextFireTime(_:fireTime:)

*Instance Method*

Sets the time on the timebase’s timeline at which the timer dispatch source should fire next.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func setTimerNextFireTime<T>(_ timer: T, fireTime: CMTime) throws where T : DispatchSourceTimer
```

## See Also

### Setting Timers

- [`setTimerNextFireTime(_:fireTime:)`](settimernextfiretime(__firetime_)-13hjt~76b481.md) — Sets the time on the timebase’s timeline at which the timer should fire next.
- [`setTimerToFireImmediately(_:)`](settimertofireimmediately(__)-9t3wi~c60940.md) — Sets the timer to fire immediately once, overriding any previous calls.
- [`setTimerToFireImmediately(_:)`](settimertofireimmediately(__)-4903g~44a182.md) — Sets the timer dispatch source to fire immediately once, overriding any previous calls.
