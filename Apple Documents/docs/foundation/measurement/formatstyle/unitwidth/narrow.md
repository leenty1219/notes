---
title: "narrow"
path: /documentation/foundation/measurement/formatstyle/unitwidth/narrow
url: https://developer.apple.com/documentation/foundation/measurement/formatstyle/unitwidth/narrow
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# narrow

*Type Property*

The shortest unit width.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var narrow: Measurement<UnitType>.FormatStyle.UnitWidth { get }
```

## Discussion

This width may condense the spacing between the value and the unit; for example, `37.20Cal` or `37,2L`.

## See Also

### Unit widths

- [`wide`](wide.md) — A unit width that shows the full unit name.
- [`abbreviated`](abbreviated.md) — An abbreviated unit width.
