---
title: "Publishers.MergeMany"
path: /documentation/combine/publishers/mergemany
url: https://developer.apple.com/documentation/combine/publishers/mergemany
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.MergeMany

*Structure*

A publisher created by applying the merge function to an arbitrary number of upstream publishers.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct MergeMany<Upstream> where Upstream : Publisher
```

## Topics

### Creating a merge many publisher

- [`init(_:)`](mergemany/init(__)-1hsqd~2cbe8f.md) — Creates a publisher created by applying the merge function to an arbitrary number of upstream publishers.
- [`init(_:)`](mergemany/init(__)-3hrmo~4bc237.md) — Creates a publisher created by applying the merge function to a sequence of upstream publishers.

### Merging elements

- [`merge(with:)`](mergemany/merge(with_)~3590ce.md) — Combines elements from this publisher with those from another publisher of the same type, delivering an interleaved sequence of elements.

### Declaring supporting types

- [`Publishers.MergeMany.Output`](mergemany/output.md) — The kind of values published by this publisher.
- [`Publishers.MergeMany.Failure`](mergemany/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`publishers`](mergemany/publishers.md) — The array of upstream publishers that this publisher merges together.

### Comparing publishers

- [`==(_:_:)`](mergemany/==(____)~01cdb1.md) — Returns a Boolean value that indicates whether two publishers are equivalent.

### Default Implementations

- [Equatable Implementations](mergemany/equatable-implementations.md)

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
- [`Publishers.Merge8`](merge8.md) — A publisher created by applying the merge function to eight upstream publishers.
- [`Publishers.Zip`](zip.md) — A publisher created by applying the zip function to two upstream publishers.
- [`Publishers.Zip3`](zip3.md) — A publisher created by applying the zip function to three upstream publishers.
- [`Publishers.Zip4`](zip4.md) — A publisher created by applying the zip function to four upstream publishers.
