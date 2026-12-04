---
title: "merge(with:_:_:_:)"
path: /documentation/combine/publishers/merge/merge(with:_:_:_:)
url: https://developer.apple.com/documentation/combine/publishers/merge/merge(with:_:_:_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# merge(with:_:_:_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func merge<Z, Y, X, W>(with z: Z, _ y: Y, _ x: X, _ w: W) -> Publishers.Merge6<A, B, Z, Y, X, W> where Z : Publisher, Y : Publisher, X : Publisher, W : Publisher, B.Failure == Z.Failure, B.Output == Z.Output, Z.Failure == Y.Failure, Z.Output == Y.Output, Y.Failure == X.Failure, Y.Output == X.Output, X.Failure == W.Failure, X.Output == W.Output
```

## See Also

### Merging elements

- [`merge(with:)`](merge(with_)~3590ce.md)
- [`merge(with:_:)`](merge(with___)~d61a72.md)
- [`merge(with:_:_:)`](merge(with_____)~8a7fb3.md)
- [`merge(with:_:_:_:_:)`](merge(with_________)~6334ae.md)
- [`merge(with:_:_:_:_:_:)`](merge(with___________)~cb497b.md)
