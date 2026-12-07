---
title: "merge(with:_:)"
path: /documentation/combine/publishers/merge/merge(with:_:)
url: https://developer.apple.com/documentation/combine/publishers/merge/merge(with:_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# merge(with:_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func merge<Z, Y>(with z: Z, _ y: Y) -> Publishers.Merge4<A, B, Z, Y> where Z : Publisher, Y : Publisher, B.Failure == Z.Failure, B.Output == Z.Output, Z.Failure == Y.Failure, Z.Output == Y.Output
```

## See Also

### Merging elements

- [`merge(with:)`](merge(with_)~3590ce.md)
- [`merge(with:_:_:)`](merge(with_____)~8a7fb3.md)
- [`merge(with:_:_:_:)`](merge(with_______)~8bdb11.md)
- [`merge(with:_:_:_:_:)`](merge(with_________)~6334ae.md)
- [`merge(with:_:_:_:_:_:)`](merge(with___________)~cb497b.md)
