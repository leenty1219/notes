---
title: "merge(with:_:_:)"
path: /documentation/combine/publishers/merge4/merge(with:_:_:)
url: https://developer.apple.com/documentation/combine/publishers/merge4/merge(with:_:_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# merge(with:_:_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func merge<Z, Y, X>(with z: Z, _ y: Y, _ x: X) -> Publishers.Merge7<A, B, C, D, Z, Y, X> where Z : Publisher, Y : Publisher, X : Publisher, D.Failure == Z.Failure, D.Output == Z.Output, Z.Failure == Y.Failure, Z.Output == Y.Output, Y.Failure == X.Failure, Y.Output == X.Output
```

## See Also

### Merging elements

- [`merge(with:)`](merge(with_)~3590ce.md)
- [`merge(with:_:)`](merge(with___)~d61a72.md)
- [`merge(with:_:_:_:)`](merge(with_______)~8bdb11.md)
