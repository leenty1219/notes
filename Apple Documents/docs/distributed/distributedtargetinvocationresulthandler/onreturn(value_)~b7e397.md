---
title: "onReturn(value:)"
path: /documentation/distributed/distributedtargetinvocationresulthandler/onreturn(value:)
url: https://developer.apple.com/documentation/distributed/distributedtargetinvocationresulthandler/onreturn(value:)
kind: method
module: Distributed
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# onReturn(value:)

*Instance Method*

Invoked when the distributed target execution returns successfully. The `value` is the return value of the executed distributed invocation target.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func onReturn<Success>(value: Success) async throws
```

### Serialization Requirement

Implementations of this method must ensure that the `Success` type parameter conforms to the types’ `SerializationRequirement`.
