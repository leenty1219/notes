---
title: "DistributedActorSystemError"
path: /documentation/distributed/distributedactorsystemerror
url: https://developer.apple.com/documentation/distributed/distributedactorsystemerror
kind: protocol
module: Distributed
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# DistributedActorSystemError

*Protocol*

Error protocol to which errors thrown by any `DistributedActorSystem` should conform.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol DistributedActorSystemError : Error
```

## Relationships

### Inherits From

- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`DistributedActorCodingError`](distributedactorcodingerror.md) — Error thrown by distributed actor systems while encountering encoding/decoding issues.
- [`ExecuteDistributedTargetError`](executedistributedtargeterror.md) — Error thrown by [`executeDistributedTarget(on:target:invocationDecoder:handler:)`](distributedactorsystem/executedistributedtarget(on_target_invocationdecoder_handler_)~f4b49a.md).
- [`LocalTestingDistributedActorSystemError`](localtestingdistributedactorsystemerror.md)

## See Also

### Errors

- [`DistributedActorCodingError`](distributedactorcodingerror.md) — Error thrown by distributed actor systems while encountering encoding/decoding issues.
- [`ExecuteDistributedTargetError`](executedistributedtargeterror.md) — Error thrown by [`executeDistributedTarget(on:target:invocationDecoder:handler:)`](distributedactorsystem/executedistributedtarget(on_target_invocationdecoder_handler_)~f4b49a.md).
- [`LocalTestingDistributedActorSystemError`](localtestingdistributedactorsystemerror.md)
