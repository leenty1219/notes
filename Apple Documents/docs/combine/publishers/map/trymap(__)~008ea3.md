---
title: "tryMap(_:)"
path: /documentation/combine/publishers/map/trymap(_:)
url: https://developer.apple.com/documentation/combine/publishers/map/trymap(_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# tryMap(_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func tryMap<T>(_ transform: @escaping (Output) throws -> T) -> Publishers.TryMap<Upstream, T>
```

## See Also

### Mapping elements

- [`map(_:)`](map(__)~d86dda.md)
