---
title: "NSWrapCalendarComponents"
path: /documentation/foundation/nswrapcalendarcomponents
url: https://developer.apple.com/documentation/foundation/nswrapcalendarcomponents
kind: var
module: Foundation
platforms: "iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# NSWrapCalendarComponents

*Global Variable*

Specifies that the components specified for an `NSDateComponents` object should be incremented and wrap around to zero/one on overflow, but should not cause higher units to be incremented.

**Availability:** iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
var NSWrapCalendarComponents: Int { get }
```

## See Also

### Constants

- [`wrapComponents`](nscalendar/options/wrapcomponents.md) — Specifies that the components specified for an `NSDateComponents` object should be incremented and wrap around to zero/one on overflow, but should not cause higher units to be incremented.
- [`matchStrictly`](nscalendar/options/matchstrictly.md) — Specifies that the operation should travel as far forward or backward as necessary looking for a match.
- [`searchBackwards`](nscalendar/options/searchbackwards.md) — Specifies that the operation should travel backwards to find the previous match before the given date.
- [`matchPreviousTimePreservingSmallerUnits`](nscalendar/options/matchprevioustimepreservingsmallerunits.md) — Specifies that, when there is no matching time before the end of the next instance of the next highest unit specified in the given `NSDateComponents` object, this method uses the *previous* existing value of the missing unit and preserve...
- [`matchNextTimePreservingSmallerUnits`](nscalendar/options/matchnexttimepreservingsmallerunits.md) — Specifies that, when there is no matching time before the end of the next instance of the next highest unit specified in the given `NSDateComponents` object, this method uses the *next* existing value of the missing unit and preserves th...
- [`matchNextTime`](nscalendar/options/matchnexttime.md) — Specifies that, when there is no matching time before the end of the next instance of the next highest unit specified in the given `NSDateComponents` object, this method uses the *next* existing value of the missing unit and *does not* p...
- [`matchFirst`](nscalendar/options/matchfirst.md) — Specifies that, if there are two or more matching times, the operation should return the first occurrence.
- [`matchLast`](nscalendar/options/matchlast.md) — Specifies that, if there are two or more matching times, the operation should return the last occurrence.
