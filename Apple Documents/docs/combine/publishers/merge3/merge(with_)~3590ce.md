---
title: "merge(with:)"
path: /documentation/combine/publishers/merge3/merge(with:)
url: https://developer.apple.com/documentation/combine/publishers/merge3/merge(with:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# merge(with:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func merge<P>(with other: P) -> Publishers.Merge4<A, B, C, P> where P : Publisher, C.Failure == P.Failure, C.Output == P.Output
```

## See Also

### Merging elements

- [`merge(with:_:)`](merge(with___)~d61a72.md)
- [`merge(with:_:_:)`](merge(with_____)~8a7fb3.md)
- [`merge(with:_:_:_:)`](merge(with_______)~8bdb11.md)
- [`merge(with:_:_:_:_:)`](merge(with_________)~6334ae.md)
