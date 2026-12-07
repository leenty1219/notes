---
title: "LocalTestingDistributedActorSystemError"
path: /documentation/distributed/localtestingdistributedactorsystemerror
url: https://developer.apple.com/documentation/distributed/localtestingdistributedactorsystemerror
kind: struct
module: Distributed
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# LocalTestingDistributedActorSystemError

*Structure*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct LocalTestingDistributedActorSystemError
```

## Topics

### Initializers

- [`init(message:)`](localtestingdistributedactorsystemerror/init(message_)~f93749.md)

### Instance Properties

- [`message`](localtestingdistributedactorsystemerror/message.md)

## Relationships

### Conforms To

- [`DistributedActorSystemError`](distributedactorsystemerror.md) — Error protocol to which errors thrown by any `DistributedActorSystem` should conform.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Errors

- [`DistributedActorCodingError`](distributedactorcodingerror.md) — Error thrown by distributed actor systems while encountering encoding/decoding issues.
- [`DistributedActorSystemError`](distributedactorsystemerror.md) — Error protocol to which errors thrown by any `DistributedActorSystem` should conform.
- [`ExecuteDistributedTargetError`](executedistributedtargeterror.md) — Error thrown by [`executeDistributedTarget(on:target:invocationDecoder:handler:)`](distributedactorsystem/executedistributedtarget(on_target_invocationdecoder_handler_)~f4b49a.md).
