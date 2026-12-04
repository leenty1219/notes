---
title: "defaultPriority"
path: /documentation/foundation/urlsessiontask/defaultpriority
url: https://developer.apple.com/documentation/foundation/urlsessiontask/defaultpriority
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# defaultPriority

*Type Property*

The default URL session task priority, used implicitly for any task you have not prioritized.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class let defaultPriority: Float
```

## Discussion

The floating point value of this constant is `0.5`.

## See Also

### Priority constants

- [`lowPriority`](lowpriority.md) — A low URL session task priority, with a floating point value above the minimum of `0` and below the default value.
- [`highPriority`](highpriority.md) — A high URL session task priority, with a floating point value above the default value and below the maximum of `1.0`.
