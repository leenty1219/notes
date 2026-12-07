---
title: "startDate"
path: /documentation/avfoundation/avmutablemetadataitem/startdate
url: https://developer.apple.com/documentation/avfoundation/avmutablemetadataitem/startdate
kind: property
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# startDate

*Instance Property*

The start date of the timed metadata.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var startDate: Date? { get set }
```

## Discussion

The value is `nil` if the metadata item doesn’t provide a start date.

## See Also

### Accessing timing

- [`time`](time.md) — The timestamp for a mutable metadata item.
- [`duration`](duration.md) — The duration of a mutable metadata item.
