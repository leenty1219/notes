---
title: "intersects(integersIn:)"
path: /documentation/foundation/indexset/intersects(integersin:)-9cq7w
url: https://developer.apple.com/documentation/foundation/indexset/intersects(integersin:)-9cq7w
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# intersects(integersIn:)

*Instance Method*

Returns `true` if `self` intersects any of the integers in `range`.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func intersects<R>(integersIn range: R) -> Bool where R : RangeExpression, R.Bound == Int
```
