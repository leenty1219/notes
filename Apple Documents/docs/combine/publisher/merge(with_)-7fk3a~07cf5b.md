---
title: "merge(with:)"
path: /documentation/combine/publisher/merge(with:)-7fk3a
url: https://developer.apple.com/documentation/combine/publisher/merge(with:)-7fk3a
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# merge(with:)

*Instance Method*

Combines elements from this publisher with those from another publisher of the same type, delivering an interleaved sequence of elements.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func merge(with other: Self) -> Publishers.MergeMany<Self>
```

## Parameters

- `other`: Another publisher of this publisher’s type.

## Return Value

A publisher that emits an event when either upstream publisher emits an event.

## See Also

### Republishing elements from multiple publishers as an interleaved stream

- [`merge(with:)`](merge(with_)-7qt71~6926a5.md) — Combines elements from this publisher with those from another publisher, delivering an interleaved sequence of elements.
- [`merge(with:_:)`](merge(with___)~d61a72.md) — Combines elements from this publisher with those from two other publishers, delivering an interleaved sequence of elements.
- [`merge(with:_:_:)`](merge(with_____)~8a7fb3.md) — Combines elements from this publisher with those from three other publishers, delivering an interleaved sequence of elements.
- [`merge(with:_:_:_:)`](merge(with_______)~8bdb11.md) — Combines elements from this publisher with those from four other publishers, delivering an interleaved sequence of elements.
- [`merge(with:_:_:_:_:)`](merge(with_________)~6334ae.md) — Combines elements from this publisher with those from five other publishers, delivering an interleaved sequence of elements.
- [`merge(with:_:_:_:_:_:)`](merge(with___________)~cb497b.md) — Combines elements from this publisher with those from six other publishers, delivering an interleaved sequence of elements.
- [`merge(with:_:_:_:_:_:_:)`](merge(with_____________)~6dfce7.md) — Combines elements from this publisher with those from seven other publishers, delivering an interleaved sequence of elements.
