---
title: "CFCalendarGetIdentifier(_:)"
path: /documentation/corefoundation/cfcalendargetidentifier(_:)
url: https://developer.apple.com/documentation/corefoundation/cfcalendargetidentifier(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCalendarGetIdentifier(_:)

*Function*

Returns the given calendar’s identifier.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCalendarGetIdentifier(_ calendar: CFCalendar!) -> CFCalendarIdentifier!
```

## Parameters

- `calendar`: The calendar to examine.

## Return Value

A string representation of `calendar`’s identifier. Calendar identifier constants can be found in [`CFLocale`](cflocale.md). Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).
