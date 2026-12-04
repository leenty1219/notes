---
title: "LocalTestingDistributedActorSystem"
path: /documentation/distributed/localtestingdistributedactorsystem
url: https://developer.apple.com/documentation/distributed/localtestingdistributedactorsystem
kind: class
module: Distributed
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# LocalTestingDistributedActorSystem

*Class*

A `DistributedActorSystem` designed for local only testing.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
final class LocalTestingDistributedActorSystem
```

## Overview

It will crash on any attempt of remote communication, but can be useful for learning about `distributed actor` isolation, as well as early prototyping stages of development where a real system is not necessary yet.

## Topics

### Initializers

- [`init()`](localtestingdistributedactorsystem/init().md)

## Relationships

### Conforms To

- [`DistributedActorSystem`](distributedactorsystem.md) — A distributed actor system underpins and implements all functionality of distributed actors.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Local Testing

- [`LocalTestingActorID`](localtestingactorid.md)
- [`LocalTestingActorAddress`](localtestingactoraddress.md) *(deprecated)*
- [`LocalTestingInvocationEncoder`](localtestinginvocationencoder.md)
- [`LocalTestingInvocationDecoder`](localtestinginvocationdecoder.md)
- [`LocalTestingInvocationResultHandler`](localtestinginvocationresulthandler.md)
