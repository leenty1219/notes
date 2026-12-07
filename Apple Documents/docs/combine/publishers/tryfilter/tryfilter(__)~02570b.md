---
title: "tryFilter(_:)"
path: /documentation/combine/publishers/tryfilter/tryfilter(_:)
url: https://developer.apple.com/documentation/combine/publishers/tryfilter/tryfilter(_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# tryFilter(_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func tryFilter(_ isIncluded: @escaping (Publishers.TryFilter<Upstream>.Output) throws -> Bool) -> Publishers.TryFilter<Upstream>
```

## See Also

### Filtering elements

- [`filter(_:)`](filter(__)~1c174b.md)
