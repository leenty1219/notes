---
title: "generatesCalendarDates"
path: /documentation/foundation/dateformatter/generatescalendardates
url: https://developer.apple.com/documentation/foundation/dateformatter/generatescalendardates
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# generatesCalendarDates

*Instance Property*

Indicates whether the formatter generates the deprecated calendar date type.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var generatesCalendarDates: Bool { get set }
```

## Discussion

This property is [`true`](../../swift/true.md) if the formatter generates the deprecated [`NSCalendarDate`](../nscalendardate.md) type, and is [`false`](../../swift/false.md) otherwise. You should use [`Date`](../date.md) and [`Calendar`](../calendar.md) rather than [`NSCalendarDate`](../nscalendardate.md).
