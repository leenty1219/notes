---
title: "ExecuteDistributedTargetError"
path: /documentation/distributed/executedistributedtargeterror
url: https://developer.apple.com/documentation/distributed/executedistributedtargeterror
kind: struct
module: Distributed
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# ExecuteDistributedTargetError

*Structure*

Error thrown by [`executeDistributedTarget(on:target:invocationDecoder:handler:)`](distributedactorsystem/executedistributedtarget(on_target_invocationdecoder_handler_)~f4b49a.md).

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct ExecuteDistributedTargetError
```

## Overview

Inspect the [`errorCode`](executedistributedtargeterror/errorcode-swift.property.md) for details about the underlying reason this error was thrown.

## Topics

### Initializers

- [`init(message:)`](executedistributedtargeterror/init(message_)~f93749.md)
- [`init(message:errorCode:)`](executedistributedtargeterror/init(message_errorcode_)~509584.md)

### Instance Properties

- [`errorCode`](executedistributedtargeterror/errorcode-swift.property.md)
- [`message`](executedistributedtargeterror/message.md)

### Enumerations

- [`ExecuteDistributedTargetError.ErrorCode`](executedistributedtargeterror/errorcode-swift.enum.md)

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
- [`LocalTestingDistributedActorSystemError`](localtestingdistributedactorsystemerror.md)
