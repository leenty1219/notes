---
title: "NSDecimalNumber.RoundingMode.plain"
path: /documentation/foundation/nsdecimalnumber/roundingmode/plain
url: https://developer.apple.com/documentation/foundation/nsdecimalnumber/roundingmode/plain
kind: case
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSDecimalNumber.RoundingMode.plain

*Case*

Round to the closest possible return value; when caught halfway between two positive numbers, round up; when caught between two negative numbers, round down.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case plain
```

## See Also

### Constants

- [`NSDecimalNumber.RoundingMode.down`](down.md) — Round return values down.
- [`NSDecimalNumber.RoundingMode.up`](up.md) — Round return values up.
- [`NSDecimalNumber.RoundingMode.bankers`](bankers.md) — Round to the closest possible return value; when halfway between two possibilities, return the possibility whose last digit is even.
