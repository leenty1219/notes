---
title: "decodeReturnType()"
path: /documentation/distributed/distributedtargetinvocationdecoder/decodereturntype()-4zo48
url: https://developer.apple.com/documentation/distributed/distributedtargetinvocationdecoder/decodereturntype()-4zo48
kind: method
module: Distributed
---

# decodeReturnType()

*Instance Method*

Attempt to decode the known return type of the distributed invocation.

```swift
@export(implementation) mutating func decodeReturnType() throws -> (any Any.Type)?
```

## Discussion

It is legal to implement this by returning `nil`, and then the system will take the concrete return type from the located function signature.
