---
title: "filter(_:)"
path: /documentation/combine/publishers/filter/filter(_:)
url: https://developer.apple.com/documentation/combine/publishers/filter/filter(_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# filter(_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func filter(_ isIncluded: @escaping (Publishers.Filter<Upstream>.Output) -> Bool) -> Publishers.Filter<Upstream>
```

## See Also

### Filtering elements

- [`tryFilter(_:)`](tryfilter(__)~02570b.md)
