---
title: "right(columns:)"
path: /documentation/os/oslogstringalignment/right(columns:)
url: https://developer.apple.com/documentation/os/oslogstringalignment/right(columns:)
kind: method
module: os
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+"
---

# right(columns:)

*Type Method*

Aligns the value on the right side of a column with the specified width.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS, watchOS 7.0+

```swift
static func right(columns: @autoclosure @escaping () -> Int) -> OSLogStringAlignment
```

## Parameters

- `columns`: The width of the item in characters.

## Return Value

A string-alignment structure with the specified value.

## See Also

### Getting a Custom String Alignment

- [`left(columns:)`](left(columns_)~c6b6ba.md) — Aligns the value on the left side of a column with the specified width.
