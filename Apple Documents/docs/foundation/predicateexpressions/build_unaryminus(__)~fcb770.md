---
title: "build_UnaryMinus(_:)"
path: /documentation/foundation/predicateexpressions/build_unaryminus(_:)
url: https://developer.apple.com/documentation/foundation/predicateexpressions/build_unaryminus(_:)
kind: method
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# build_UnaryMinus(_:)

*Type Method*

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static func build_UnaryMinus<T>(_ inner: T) -> PredicateExpressions.UnaryMinus<T> where T : PredicateExpression, T.Output : SignedNumeric
```
