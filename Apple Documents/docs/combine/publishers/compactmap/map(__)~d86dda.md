---
title: "map(_:)"
path: /documentation/combine/publishers/compactmap/map(_:)
url: https://developer.apple.com/documentation/combine/publishers/compactmap/map(_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# map(_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func map<T>(_ transform: @escaping (Output) -> T) -> Publishers.CompactMap<Upstream, T>
```

## See Also

### Mapping elements

- [`compactMap(_:)`](compactmap(__)~a27cf7.md)
