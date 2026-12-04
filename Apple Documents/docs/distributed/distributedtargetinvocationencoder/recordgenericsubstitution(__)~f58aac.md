---
title: "recordGenericSubstitution(_:)"
path: /documentation/distributed/distributedtargetinvocationencoder/recordgenericsubstitution(_:)
url: https://developer.apple.com/documentation/distributed/distributedtargetinvocationencoder/recordgenericsubstitution(_:)
kind: method
module: Distributed
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# recordGenericSubstitution(_:)

*Instance Method*

The arguments must be encoded order-preserving, and once `decodeGenericSubstitutions` is called, the substitutions must be returned in the same order in which they were recorded.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
mutating func recordGenericSubstitution<T>(_ type: T.Type) throws
```

## Parameters

- `type`: A generic substitution type to be recorded for this invocation.
