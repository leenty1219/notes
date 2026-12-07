---
title: "floorsDescended"
path: /documentation/coremotion/cmpedometerdata/floorsdescended
url: https://developer.apple.com/documentation/coremotion/cmpedometerdata/floorsdescended
kind: property
module: Core Motion
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+"
---

# floorsDescended

*Instance Property*

The approximate number of floors descended by walking.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+

```swift
var floorsDescended: NSNumber? { get }
```

## Discussion

This value reflects only the floors descended while the user was walking or running down stairs and does not reflect the floors descended by elevator or other assisted means. A single floor has a height of approximately three meters. The value in this property is `nil` when floor counting is not supported on the current device.

## See Also

### Getting the Floor Counts

- [`floorsAscended`](floorsascended.md) — The approximate number of floors ascended by walking.
