---
title: "Subscribers.Demand"
path: /documentation/combine/subscribers/demand
url: https://developer.apple.com/documentation/combine/subscribers/demand
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Subscribers.Demand

*Structure*

A requested number of items, sent to a publisher from a subscriber through the subscription.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen struct Demand
```

## Mentioned in

- [Processing Published Elements with Subscribers](../processing-published-elements-with-subscribers.md)

## Topics

### Creating a demand instance

- [`max(_:)`](demand/max(__)~2a4efd.md) — Creates a demand for the given maximum number of elements.

### Using special demands

- [`unlimited`](demand/unlimited.md) — A request for as many values as the publisher can produce.
- [`none`](demand/none.md) — A request for no elements from the publisher.

### Inspecing demand properties

- [`max`](demand/max.md) — The number of requested values.

### Encoding and decoding

- [`encode(to:)`](demand/encode(to_)~8c7f99.md) — Encodes the demand to the provide encoder.
- [`init(from:)`](demand/init(from_)~ac2c58.md) — Creates a demand instance from a decoder.

### Performing mathematical operations

- [`*(_:_:)`](demand/_(____)~1f2dbd.md) — Returns the result of multiplying a demand by an integer.
- [`*=(_:_:)`](demand/_=(____)~ab8f7c.md) — Multiplies a demand by an integer, and assigns the result to the demand.
- [`+(_:_:)`](demand/+(____)-2hdad~33cdc2.md) — Returns the result of adding two demands. When adding any value to `.unlimited`, the result is `.unlimited`.
- [`+(_:_:)`](demand/+(____)-902we~7aac69.md) — Returns the result of adding an integer to a demand.
- [`+=(_:_:)`](demand/+=(____)-20lis~2e2abc.md) — Adds two demands, and assigns the result to the first demand.
- [`+=(_:_:)`](demand/+=(____)-3k1hv~48cb42.md) — Adds an integer to a demand, and assigns the result to the demand.
- [`-(_:_:)`](demand/-(____)-1r0gm~a084d7.md) — Returns the result of subtracting one demand from another.
- [`-(_:_:)`](demand/-(____)-6mw4s~a76493.md) — Returns the result of subtracting an integer from a demand.
- [`-=(_:_:)`](demand/-=(____)-1d0m9~569094.md) — Subtracts one demand from another, and assigns the result to the first demand.
- [`-=(_:_:)`](demand/-=(____)-9pwnc~0861b7.md) — Subtracts an integer from a demand, and assigns the result to the demand.

### Comparing demands

- [`==(_:_:)`](demand/==(____)-4oy8i~fff03c.md) — Returns a Boolean value that indicates whether a given number of elements matches the request of a given demand.
- [`==(_:_:)`](demand/==(____)-7246z~f25944.md) — Returns a Boolean value that indicates whether a demand requests the given number of elements.
- [`!=(_:_:)`](demand/!=(____)-3j2h8~4f23c0.md) — Returns a Boolean value that indicates whether an integer is unequal to a demand.
- [`!=(_:_:)`](demand/!=(____)-2dj1p~432136.md) — Returns a Boolean value that indicates whether a demand isn’t equal to an integer.
- [`<(_:_:)`](demand/_(____)-1wuod~6c820b.md) — Returns a Boolean that indicates a given number of elements is less than the maximum specified by the demand.
- [`<(_:_:)`](demand/_(____)-ciby~d4a54d.md) — Returns a Boolean that indicates whether the demand requests fewer than the given number of elements.
- [`<(_:_:)`](demand/_(____)-8nf1g~c7c8ed.md) — Returns a Boolean that indicates whether the first demand requests fewer elements than the second.
- [`<=(_:_:)`](demand/_=(____)-5f62z~6e5332.md) — Returns a Boolean value that indicates a given number of elements is less than or equal the maximum specified by the demand.
- [`<=(_:_:)`](demand/_=(____)-2otvi~00dab4.md) — Returns a Boolean that indicates whether the demand requests fewer or the same number of elements as the given integer.
- [`<=(_:_:)`](demand/_=(____)-9cywv~cd2e67.md) — Returns a Boolean value that indicates whether the first demand requests fewer or the same number of elements as the second.
- [`>(_:_:)`](demand/_(____)-35p6f~33344f.md) — Returns a Boolean that indicates a given number of elements is greater than the maximum specified by the demand.
- [`>(_:_:)`](demand/_(____)-4k1xp~a79097.md) — Returns a Boolean that indicates whether the demand requests more than the given number of elements.
- [`>(_:_:)`](demand/_(____)-74yle~5bc44e.md) — Returns a Boolean that indicates whether the first demand requests more elements than the second.
- [`>=(_:_:)`](demand/_=(____)-6lv9s~a8d749.md) — Returns a Boolean that indicates a given number of elements is greater than or equal to the maximum specified by the demand.
- [`>=(_:_:)`](demand/_=(____)-28c1e~526966.md) — Returns a Boolean that indicates whether the first demand requests more or the same number of elements as the second.
- [`>=(_:_:)`](demand/_=(____)-5xnt~3d4c25.md) — Returns a Boolean that indicates whether the first demand requests more or the same number of elements as the second.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Comparable`](../../swift/comparable.md) — A type that can be compared using the relational operators `<`, `<=`, `>=`, and `>`.
- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
