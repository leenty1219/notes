---
title: "replaceNil(with:)"
path: /documentation/combine/publishers/sequence/replacenil(with:)
url: https://developer.apple.com/documentation/combine/publishers/sequence/replacenil(with:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# replaceNil(with:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func replaceNil<T>(with output: T) -> Publishers.Sequence<[Publishers.Sequence<Elements, Failure>.Output], Failure> where Elements.Element == T?
```

## See Also

### Mapping elements

- [`map(_:)`](map(__)~d86dda.md)
- [`scan(_:_:)`](scan(____)~29fb9b.md)
- [`setFailureType(to:)`](setfailuretype(to_)~5ac4f4.md)
