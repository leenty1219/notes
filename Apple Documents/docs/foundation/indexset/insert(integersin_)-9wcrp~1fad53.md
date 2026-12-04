---
title: "insert(integersIn:)"
path: /documentation/foundation/indexset/insert(integersin:)-9wcrp
url: https://developer.apple.com/documentation/foundation/indexset/insert(integersin:)-9wcrp
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# insert(integersIn:)

*Instance Method*

Insert a range of integers into the `IndexSet`.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
mutating func insert<R>(integersIn range: R) where R : RangeExpression, R.Bound == Int
```
