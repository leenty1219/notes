---
title: "Calendar.RepeatedTimePolicy.last"
path: /documentation/foundation/calendar/repeatedtimepolicy/last
url: https://developer.apple.com/documentation/foundation/calendar/repeatedtimepolicy/last
kind: case
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Calendar.RepeatedTimePolicy.last

*Case*

If there are two or more matching times (all the components are the same, including isLeapMonth) before the end of the next instance of the next higher component to the highest specified component, then the algorithm will return the last occurrence.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case last
```

## See Also

### Enumeration Cases

- [`Calendar.RepeatedTimePolicy.first`](first.md) — If there are two or more matching times (all the components are the same, including isLeapMonth) before the end of the next instance of the next higher component to the highest specified component, then the algorithm will return the firs...
