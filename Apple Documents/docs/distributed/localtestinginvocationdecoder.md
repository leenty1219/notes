---
title: "LocalTestingInvocationDecoder"
path: /documentation/distributed/localtestinginvocationdecoder
url: https://developer.apple.com/documentation/distributed/localtestinginvocationdecoder
kind: class
module: Distributed
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# LocalTestingInvocationDecoder

*Class*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
final class LocalTestingInvocationDecoder
```

## Relationships

### Conforms To

- [`DistributedTargetInvocationDecoder`](distributedtargetinvocationdecoder.md) — Decoder that must be provided to `executeDistributedTarget` and is used by the Swift runtime to decode arguments of the invocation.

## See Also

### Local Testing

- [`LocalTestingDistributedActorSystem`](localtestingdistributedactorsystem.md) — A `DistributedActorSystem` designed for local only testing.
- [`LocalTestingActorID`](localtestingactorid.md)
- [`LocalTestingActorAddress`](localtestingactoraddress.md) *(deprecated)*
- [`LocalTestingInvocationEncoder`](localtestinginvocationencoder.md)
- [`LocalTestingInvocationResultHandler`](localtestinginvocationresulthandler.md)
