---
title: "lowPriority"
path: /documentation/foundation/urlsessiontask/lowpriority
url: https://developer.apple.com/documentation/foundation/urlsessiontask/lowpriority
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# lowPriority

*Type Property*

A low URL session task priority, with a floating point value above the minimum of `0` and below the default value.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class let lowPriority: Float
```

## See Also

### Priority constants

- [`defaultPriority`](defaultpriority.md) — The default URL session task priority, used implicitly for any task you have not prioritized.
- [`highPriority`](highpriority.md) — A high URL session task priority, with a floating point value above the default value and below the maximum of `1.0`.
