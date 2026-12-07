---
title: "init(_:_:)"
path: /documentation/foundation/predicateexpressions/optionalflatmap/init(_:_:)-3sqz7
url: https://developer.apple.com/documentation/foundation/predicateexpressions/optionalflatmap/init(_:_:)-3sqz7
kind: init
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# init(_:_:)

*Initializer*

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
init(_ wrapped: LHS, _ builder: (PredicateExpressions.Variable<Wrapped>) -> RHS) where RHS.Output == Result?
```
