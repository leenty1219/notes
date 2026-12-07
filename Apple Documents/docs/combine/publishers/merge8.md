---
title: "Publishers.Merge8"
path: /documentation/combine/publishers/merge8
url: https://developer.apple.com/documentation/combine/publishers/merge8
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.Merge8

*Structure*

A publisher created by applying the merge function to eight upstream publishers.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Merge8<A, B, C, D, E, F, G, H> where A : Publisher, B : Publisher, C : Publisher, D : Publisher, E : Publisher, F : Publisher, G : Publisher, H : Publisher, A.Failure == B.Failure, A.Output == B.Output, B.Failure == C.Failure, B.Output == C.Output, C.Failure == D.Failure, C.Output == D.Output, D.Failure == E.Failure, D.Output == E.Output, E.Failure == F.Failure, E.Output == F.Output, F.Failure == G.Failure, F.Output == G.Output, G.Failure == H.Failure, G.Output == H.Output
```

## Topics

### Creating a merge-eight publisher

- [`init(_:_:_:_:_:_:_:_:)`](merge8/init(________________)~d94372.md) — Creates a publisher created by applying the merge function to eight upstream publishers.

### Declaring supporting types

- [`Publishers.Merge8.Output`](merge8/output.md) — The kind of values published by this publisher.
- [`Publishers.Merge8.Failure`](merge8/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`a`](merge8/a.md) — A publisher to merge.
- [`b`](merge8/b.md) — A second publisher to merge.
- [`c`](merge8/c.md) — A third publisher to merge.
- [`d`](merge8/d.md) — A fourth publisher to merge.
- [`e`](merge8/e.md) — A fifth publisher to merge.
- [`f`](merge8/f.md) — A sixth publisher to merge.
- [`g`](merge8/g.md) — An seventh publisher to merge.
- [`h`](merge8/h.md) — A eighth publisher to merge.

### Comparing publishers

- [`==(_:_:)`](merge8/==(____)~01cdb1.md) — Returns a Boolean value that indicates whether two publishers are equivalent.

### Default Implementations

- [Equatable Implementations](merge8/equatable-implementations.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Combining elements from multiple publishers

- [`Publishers.CombineLatest`](combinelatest.md) — A publisher that receives and combines the latest elements from two publishers.
- [`Publishers.CombineLatest3`](combinelatest3.md) — A publisher that receives and combines the latest elements from three publishers.
- [`Publishers.CombineLatest4`](combinelatest4.md) — A publisher that receives and combines the latest elements from four publishers.
- [`Publishers.Merge`](merge.md) — A publisher created by applying the merge function to two upstream publishers.
- [`Publishers.Merge3`](merge3.md) — A publisher created by applying the merge function to three upstream publishers.
- [`Publishers.Merge4`](merge4.md) — A publisher created by applying the merge function to four upstream publishers.
- [`Publishers.Merge5`](merge5.md) — A publisher created by applying the merge function to five upstream publishers.
- [`Publishers.Merge6`](merge6.md) — A publisher created by applying the merge function to six upstream publishers.
- [`Publishers.Merge7`](merge7.md) — A publisher created by applying the merge function to seven upstream publishers.
- [`Publishers.MergeMany`](mergemany.md) — A publisher created by applying the merge function to an arbitrary number of upstream publishers.
- [`Publishers.Zip`](zip.md) — A publisher created by applying the zip function to two upstream publishers.
- [`Publishers.Zip3`](zip3.md) — A publisher created by applying the zip function to three upstream publishers.
- [`Publishers.Zip4`](zip4.md) — A publisher created by applying the zip function to four upstream publishers.
