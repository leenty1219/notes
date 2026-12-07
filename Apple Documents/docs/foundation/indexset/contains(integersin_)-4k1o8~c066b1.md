---
title: "contains(integersIn:)"
path: /documentation/foundation/indexset/contains(integersin:)-4k1o8
url: https://developer.apple.com/documentation/foundation/indexset/contains(integersin:)-4k1o8
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# contains(integersIn:)

*Instance Method*

Returns `true` if `self` contains all of the integers in `range`.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func contains<R>(integersIn range: R) -> Bool where R : RangeExpression, R.Bound == Int
```
