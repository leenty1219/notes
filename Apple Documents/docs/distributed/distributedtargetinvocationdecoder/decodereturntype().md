---
title: "decodeReturnType()"
path: /documentation/distributed/distributedtargetinvocationdecoder/decodereturntype()
url: https://developer.apple.com/documentation/distributed/distributedtargetinvocationdecoder/decodereturntype()
kind: method
module: Distributed
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# decodeReturnType()

*Instance Method*

Attempt to decode the known return type of the distributed invocation.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
mutating func decodeReturnType() throws -> (any Any.Type)?
```

## Discussion

It is legal to implement this by returning `nil`, and then the system will take the concrete return type from the located function signature.

## Default Implementations

### DistributedTargetInvocationDecoder Implementations

- [`decodeReturnType()`](decodereturntype()-4zo48.md) — Attempt to decode the known return type of the distributed invocation. *(deprecated)*
