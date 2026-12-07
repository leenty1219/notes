---
title: "date"
path: /documentation/coremotion/cmfalldetectionevent/date
url: https://developer.apple.com/documentation/coremotion/cmfalldetectionevent/date
kind: property
module: Core Motion
platforms: "watchOS 7.2+"
---

# date

*Instance Property*

The event’s time and date.

**Availability:** watchOS 7.2+

```swift
var date: Date { get }
```

## Discussion

Use the `date` to identify a fall event. The system guarantees fall events have different `date` values.
