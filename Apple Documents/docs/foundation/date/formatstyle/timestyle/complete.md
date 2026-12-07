---
title: "complete"
path: /documentation/foundation/date/formatstyle/timestyle/complete
url: https://developer.apple.com/documentation/foundation/date/formatstyle/timestyle/complete
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# complete

*Type Property*

A time style with all components represented.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static let complete: Date.FormatStyle.TimeStyle
```

## Discussion

A `complete` time style represents the hour, minute, second, day period, and time zone components in the format. For example, `9:54:29 PM CDT`, ``for locale `en_US`.

## See Also

### Modifying a Time Style

- [`omitted`](omitted.md) — A time style with no time-related components represented.
- [`shortened`](shortened.md) — A shortened time style with only the hour, minute, and day period components represented.
- [`standard`](standard.md) — A time style with all components except the time zone represented.
