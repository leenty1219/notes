---
title: "Publishers.Sequence"
path: /documentation/combine/publishers/sequence
url: https://developer.apple.com/documentation/combine/publishers/sequence
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.Sequence

*Structure*

A publisher that publishes a given sequence of elements.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Sequence<Elements, Failure> where Elements : Sequence, Failure : Error
```

## Overview

When the publisher exhausts the elements in the sequence, the next request causes the publisher to finish.

## Topics

### Creating a sequence publisher

- [`init(sequence:)`](sequence/init(sequence_)~d44f44.md) — Creates a publisher for a sequence of elements.

### Declaring supporting types

- [`Publishers.Output`](output.md) — A publisher that publishes elements specified by a range in the sequence of published elements.

### Inspecting publisher properties

- [`sequence`](sequence/sequence.md) — The sequence of elements to publish.

### Comparing publishers

- [`==(_:_:)`](sequence/==(____)~01cdb1.md) — Returns a Boolean value that indicates whether two publishers are equivalent.

### Applying Operators

- [Publisher Operators](../publishers-sequence-publisher-operators.md) — Methods that create downstream publishers or subscribers to act on the elements they receive.

### Default Implementations

- [Equatable Implementations](sequence/equatable-implementations.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Convenience publishers

- [`Publishers.Catch`](catch.md) — A publisher that handles errors from an upstream publisher by replacing the failed publisher with another publisher.
