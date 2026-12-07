---
title: "omitted"
path: /documentation/foundation/date/formatstyle/timestyle/omitted
url: https://developer.apple.com/documentation/foundation/date/formatstyle/timestyle/omitted
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# omitted

*Type Property*

A time style with no time-related components represented.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static let omitted: Date.FormatStyle.TimeStyle
```

## Discussion

If both the date style and time style are set to `omitted`, the time is represented using the default style of `shortened`.

## See Also

### Modifying a Time Style

- [`complete`](complete.md) — A time style with all components represented.
- [`shortened`](shortened.md) — A shortened time style with only the hour, minute, and day period components represented.
- [`standard`](standard.md) — A time style with all components except the time zone represented.
