---
title: "merge(with:_:)"
path: /documentation/combine/publisher/merge(with:_:)
url: https://developer.apple.com/documentation/combine/publisher/merge(with:_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# merge(with:_:)

*Instance Method*

Combines elements from this publisher with those from two other publishers, delivering an interleaved sequence of elements.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func merge<B, C>(with b: B, _ c: C) -> Publishers.Merge3<Self, B, C> where B : Publisher, C : Publisher, Self.Failure == B.Failure, Self.Output == B.Output, B.Failure == C.Failure, B.Output == C.Output
```

## Parameters

- `b`: A second publisher.
- `c`: A third publisher.

## Return Value

A publisher that emits an event when any upstream publisher emits an event.

## Discussion

Use [`merge(with:_:)`](merge(with___)~d61a72.md) when you want to receive a new element whenever any of the upstream publishers emits an element. To receive tuples of the most-recent value from all the upstream publishers whenever any of them emit a value, use [`combineLatest(_:_:)`](combinelatest(____)-5crqg~27b198.md). To combine elements from multiple upstream publishers, use [`zip(_:_:)`](zip(____)-8d7k7~4a6f98.md).

In this example, as [`merge(with:_:)`](merge(with___)~d61a72.md) receives input from the upstream publishers, it republishes the interleaved elements to the downstream:

```swift
let pubA = PassthroughSubject<Int, Never>()
let pubB = PassthroughSubject<Int, Never>()
let pubC = PassthroughSubject<Int, Never>()

cancellable = pubA
    .merge(with: pubB, pubC)
    .sink { print("\($0)", terminator: " " )}

pubA.send(1)
pubB.send(40)
pubC.send(90)
pubA.send(2)
pubB.send(50)
pubC.send(100)

// Prints: "1 40 90 2 50 100"
```

The merged publisher continues to emit elements until all upstream publishers finish. If an upstream publisher produces an error, the merged publisher fails with that error.

## See Also

### Republishing elements from multiple publishers as an interleaved stream

- [`merge(with:)`](merge(with_)-7fk3a~07cf5b.md) — Combines elements from this publisher with those from another publisher of the same type, delivering an interleaved sequence of elements.
- [`merge(with:)`](merge(with_)-7qt71~6926a5.md) — Combines elements from this publisher with those from another publisher, delivering an interleaved sequence of elements.
- [`merge(with:_:_:)`](merge(with_____)~8a7fb3.md) — Combines elements from this publisher with those from three other publishers, delivering an interleaved sequence of elements.
- [`merge(with:_:_:_:)`](merge(with_______)~8bdb11.md) — Combines elements from this publisher with those from four other publishers, delivering an interleaved sequence of elements.
- [`merge(with:_:_:_:_:)`](merge(with_________)~6334ae.md) — Combines elements from this publisher with those from five other publishers, delivering an interleaved sequence of elements.
- [`merge(with:_:_:_:_:_:)`](merge(with___________)~cb497b.md) — Combines elements from this publisher with those from six other publishers, delivering an interleaved sequence of elements.
- [`merge(with:_:_:_:_:_:_:)`](merge(with_____________)~6dfce7.md) — Combines elements from this publisher with those from seven other publishers, delivering an interleaved sequence of elements.
