---
title: "LocalTestingActorID"
path: /documentation/distributed/localtestingactorid
url: https://developer.apple.com/documentation/distributed/localtestingactorid
kind: struct
module: Distributed
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# LocalTestingActorID

*Structure*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct LocalTestingActorID
```

## Topics

### Initializers

- [`init(id:)`](localtestingactorid/init(id_)~9f294d.md)
- [`init(parse:)`](localtestingactorid/init(parse_)~18f233.md) *(deprecated)*

### Instance Properties

- [`address`](localtestingactorid/address.md) *(deprecated)*
- [`id`](localtestingactorid/id.md)

## Relationships

### Conforms To

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Local Testing

- [`LocalTestingDistributedActorSystem`](localtestingdistributedactorsystem.md) — A `DistributedActorSystem` designed for local only testing.
- [`LocalTestingActorAddress`](localtestingactoraddress.md) *(deprecated)*
- [`LocalTestingInvocationEncoder`](localtestinginvocationencoder.md)
- [`LocalTestingInvocationDecoder`](localtestinginvocationdecoder.md)
- [`LocalTestingInvocationResultHandler`](localtestinginvocationresulthandler.md)
