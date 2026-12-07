---
title: "merge(with:)"
path: /documentation/combine/publishers/merge5/merge(with:)
url: https://developer.apple.com/documentation/combine/publishers/merge5/merge(with:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# merge(with:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func merge<P>(with other: P) -> Publishers.Merge6<A, B, C, D, E, P> where P : Publisher, E.Failure == P.Failure, E.Output == P.Output
```

## See Also

### Merging elements

- [`merge(with:_:)`](merge(with___)~d61a72.md)
- [`merge(with:_:_:)`](merge(with_____)~8a7fb3.md)
