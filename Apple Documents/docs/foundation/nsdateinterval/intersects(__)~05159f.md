---
title: "intersects(_:)"
path: /documentation/foundation/nsdateinterval/intersects(_:)
url: https://developer.apple.com/documentation/foundation/nsdateinterval/intersects(_:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# intersects(_:)

*Instance Method*

Indicates whether the receiver intersects with the specified date interval.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func intersects(_ dateInterval: DateInterval) -> Bool
```

## Parameters

- `dateInterval`: The date interval with which to check the receiver for intersection.

## Discussion

See [`intersection(with:)`](intersection(with_)~a812fc.md) for more information about determining whether two date intervals intersect.

## See Also

### Determining Intersections

- [`intersection(with:)`](intersection(with_)~a812fc.md) — Returns the intersection between the receiver and the specified date interval.
