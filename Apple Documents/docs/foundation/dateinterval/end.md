---
title: "end"
path: /documentation/foundation/dateinterval/end
url: https://developer.apple.com/documentation/foundation/dateinterval/end
kind: property
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# end

*Instance Property*

The end date.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var end: Date { get set }
```

## Discussion

Precondition: `end >= start`

## See Also

### Accessing Start Date, End Date, and Duration

- [`start`](start.md) — The start date.
- [`duration`](duration.md) — The duration.
