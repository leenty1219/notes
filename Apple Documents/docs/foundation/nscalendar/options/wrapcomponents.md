---
title: "wrapComponents"
path: /documentation/foundation/nscalendar/options/wrapcomponents
url: https://developer.apple.com/documentation/foundation/nscalendar/options/wrapcomponents
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# wrapComponents

*Type Property*

Specifies that the components specified for an `NSDateComponents` object should be incremented and wrap around to zero/one on overflow, but should not cause higher units to be incremented.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var wrapComponents: NSCalendar.Options { get }
```

## See Also

### Constants

- [`matchStrictly`](matchstrictly.md) — Specifies that the operation should travel as far forward or backward as necessary looking for a match.
- [`searchBackwards`](searchbackwards.md) — Specifies that the operation should travel backwards to find the previous match before the given date.
- [`matchPreviousTimePreservingSmallerUnits`](matchprevioustimepreservingsmallerunits.md) — Specifies that, when there is no matching time before the end of the next instance of the next highest unit specified in the given `NSDateComponents` object, this method uses the *previous* existing value of the missing unit and preserve...
- [`matchNextTimePreservingSmallerUnits`](matchnexttimepreservingsmallerunits.md) — Specifies that, when there is no matching time before the end of the next instance of the next highest unit specified in the given `NSDateComponents` object, this method uses the *next* existing value of the missing unit and preserves th...
- [`matchNextTime`](matchnexttime.md) — Specifies that, when there is no matching time before the end of the next instance of the next highest unit specified in the given `NSDateComponents` object, this method uses the *next* existing value of the missing unit and *does not* p...
- [`matchFirst`](matchfirst.md) — Specifies that, if there are two or more matching times, the operation should return the first occurrence.
- [`matchLast`](matchlast.md) — Specifies that, if there are two or more matching times, the operation should return the last occurrence.
- [`NSWrapCalendarComponents`](../../nswrapcalendarcomponents.md) — Specifies that the components specified for an `NSDateComponents` object should be incremented and wrap around to zero/one on overflow, but should not cause higher units to be incremented. *(deprecated)*
