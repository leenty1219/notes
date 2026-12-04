---
title: "setTimerNextFireTime(_:fireTime:)"
path: /documentation/coremedia/cmtimebase/settimernextfiretime(_:firetime:)-13hjt
url: https://developer.apple.com/documentation/coremedia/cmtimebase/settimernextfiretime(_:firetime:)-13hjt
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# setTimerNextFireTime(_:fireTime:)

*Instance Method*

Sets the time on the timebase’s timeline at which the timer should fire next.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func setTimerNextFireTime(_ timer: Timer, fireTime: CMTime) throws
```

## See Also

### Setting Timers

- [`setTimerNextFireTime(_:fireTime:)`](settimernextfiretime(__firetime_)-2yvaa~735ea5.md) — Sets the time on the timebase’s timeline at which the timer dispatch source should fire next.
- [`setTimerToFireImmediately(_:)`](settimertofireimmediately(__)-9t3wi~c60940.md) — Sets the timer to fire immediately once, overriding any previous calls.
- [`setTimerToFireImmediately(_:)`](settimertofireimmediately(__)-4903g~44a182.md) — Sets the timer dispatch source to fire immediately once, overriding any previous calls.
