---
title: "compactMap(_:)"
path: /documentation/combine/publishers/sequence/compactmap(_:)
url: https://developer.apple.com/documentation/combine/publishers/sequence/compactmap(_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# compactMap(_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func compactMap<T>(_ transform: (Publishers.Sequence<Elements, Failure>.Output) -> T?) -> Publishers.Sequence<[T], Failure>
```

## See Also

### Filtering elements

- [`filter(_:)`](filter(__)~1c174b.md)
- [`removeDuplicates()`](removeduplicates().md)
