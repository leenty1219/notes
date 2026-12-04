---
title: "intersection(with:)"
path: /documentation/foundation/dateinterval/intersection(with:)
url: https://developer.apple.com/documentation/foundation/dateinterval/intersection(with:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# intersection(with:)

*Instance Method*

Returns an interval that represents the interval where the given date interval and the current instance intersect.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func intersection(with dateInterval: DateInterval) -> DateInterval?
```

## Discussion

In the event that there is no intersection, the method returns nil.

## See Also

### Determining Intersections

- [`intersects(_:)`](intersects(__)~05159f.md) — Indicates whether this interval intersects the specified interval.
