---
title: "decodeErrorType()"
path: /documentation/distributed/distributedtargetinvocationdecoder/decodeerrortype()-2ey6c
url: https://developer.apple.com/documentation/distributed/distributedtargetinvocationdecoder/decodeerrortype()-2ey6c
kind: method
module: Distributed
---

# decodeErrorType()

*Instance Method*

Decode the specific error type that the distributed invocation target has recorded. Currently this effectively can only ever be `Error.self`.

```swift
@export(implementation) mutating func decodeErrorType() throws -> (any Any.Type)?
```

## Discussion

If the target known to not be throwing, or no error type was recorded, the method should return `nil`.
