---
title: "build_evaluate(_:_:)"
path: /documentation/foundation/predicateexpressions/build_evaluate(_:_:)-6h1h
url: https://developer.apple.com/documentation/foundation/predicateexpressions/build_evaluate(_:_:)-6h1h
kind: method
module: Foundation
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+"
---

# build_evaluate(_:_:)

*Type Method*

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.0+, watchOS 10.4+

```swift
static func build_evaluate<Condition, each Input>(_ predicate: Condition, _ input: repeat each Input) -> PredicateExpressions.PredicateEvaluate<Condition, repeat each Input> where Condition : PredicateExpression, repeat each Input : PredicateExpression, Condition.Output == Predicate<repeat (each Input).Output>
```
