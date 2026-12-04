---
title: "filter(_:)"
path: /documentation/combine/publishers/tryfilter/filter(_:)
url: https://developer.apple.com/documentation/combine/publishers/tryfilter/filter(_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# filter(_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func filter(_ isIncluded: @escaping (Publishers.TryFilter<Upstream>.Output) -> Bool) -> Publishers.TryFilter<Upstream>
```

## See Also

### Filtering elements

- [`tryFilter(_:)`](tryfilter(__)~02570b.md)
