---
title: "radius"
path: /documentation/eventkit/ekstructuredlocation/radius
url: https://developer.apple.com/documentation/eventkit/ekstructuredlocation/radius
kind: property
module: EventKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# radius

*Instance Property*

A minimum distance from the core location that would trigger the alarm or reminder.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
var radius: Double { get set }
```

## Discussion

To use the default radius, set this property to `0`.

## See Also

### Accessing Structured Location Properties

- [`title`](title.md) — The title of the location.
- [`geoLocation`](geolocation.md) — The core location.
