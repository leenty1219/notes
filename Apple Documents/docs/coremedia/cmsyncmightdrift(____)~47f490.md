---
title: "CMSyncMightDrift(_:_:)"
path: /documentation/coremedia/cmsyncmightdrift(_:_:)
url: https://developer.apple.com/documentation/coremedia/cmsyncmightdrift(_:_:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSyncMightDrift(_:_:)

*Function*

Returns a Boolean value that indicates whether it’s possible for one timebase or clock to drift relative to the other.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSyncMightDrift(_ clockOrTimebase1: CMClockOrTimebase, _ clockOrTimebase2: CMClockOrTimebase) -> Bool
```

## Discussion

A timebase can drift relative to another if they are ultimately mastered by clocks that can drift relative to each other.

## See Also

### Determining Clock Drift

- [`CMClockMightDrift(_:otherClock:)`](cmclockmightdrift(__otherclock_)~222e0b.md) — Returns a Boolean value that indicates whether it’s possible for two clocks to drift relative to each other.
