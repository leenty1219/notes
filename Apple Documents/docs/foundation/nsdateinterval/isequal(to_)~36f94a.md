---
title: "isEqual(to:)"
path: /documentation/foundation/nsdateinterval/isequal(to:)
url: https://developer.apple.com/documentation/foundation/nsdateinterval/isequal(to:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# isEqual(to:)

*Instance Method*

Indicates whether the receiver is equal to the specified date interval.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func isEqual(to dateInterval: DateInterval) -> Bool
```

## Parameters

- `dateInterval`: The date interval with which to check the receiver for equality.

## Return Value

[`true`](../../swift/true.md) if the [`startDate`](startdate.md) and [`duration`](duration.md) of `dateInterval` and the receiver are equal. Otherwise, [`false`](../../swift/false.md).

## See Also

### Comparing Date Intervals

- [`compare(_:)`](compare(__)~fdc881.md) — Compares the receiver with the specified date interval.
