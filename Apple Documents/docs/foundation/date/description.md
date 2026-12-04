---
title: "description"
path: /documentation/foundation/date/description
url: https://developer.apple.com/documentation/foundation/date/description
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# description

*Instance Property*

The representation is useful for debugging only. There are a number of options to acquire a formatted string for a date including: date formatters (see [NSDateFormatter](//apple_ref/occ/cl/NSDateFormatter) and [Data Formatting Guide](//apple_ref/doc/uid/10000029i)), and the `Date` function `description(locale:)`.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var description: String { get }
```

## See Also

### Describing Dates

- [`description(with:)`](description(with_)~40f07a.md) — Returns a string representation of the receiver using the given locale.
- [`customPlaygroundQuickLook`](customplaygroundquicklook.md) — A custom playground Quick Look for the date. *(deprecated)*
