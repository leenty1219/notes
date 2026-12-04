---
title: "max"
path: /documentation/combine/subscribers/demand/max
url: https://developer.apple.com/documentation/combine/subscribers/demand/max
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# max

*Instance Property*

The number of requested values.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var max: Int? { get }
```

## Discussion

The value is `nil` if the demand is [`unlimited`](unlimited.md).
