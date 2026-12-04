---
title: "build_Conjunction(lhs:rhs:)"
path: /documentation/foundation/predicateexpressions/build_conjunction(lhs:rhs:)
url: https://developer.apple.com/documentation/foundation/predicateexpressions/build_conjunction(lhs:rhs:)
kind: method
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# build_Conjunction(lhs:rhs:)

*Type Method*

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static func build_Conjunction<LHS, RHS>(lhs: LHS, rhs: RHS) -> PredicateExpressions.Conjunction<LHS, RHS> where LHS : PredicateExpression, RHS : PredicateExpression, LHS.Output == Bool, RHS.Output == Bool
```
