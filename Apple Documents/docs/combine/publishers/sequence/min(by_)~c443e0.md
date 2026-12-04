---
title: "min(by:)"
path: /documentation/combine/publishers/sequence/min(by:)
url: https://developer.apple.com/documentation/combine/publishers/sequence/min(by:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# min(by:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func min(by areInIncreasingOrder: (Publishers.Sequence<Elements, Failure>.Output, Publishers.Sequence<Elements, Failure>.Output) -> Bool) -> Optional<Publishers.Sequence<Elements, Failure>.Output>.Publisher
```

## See Also

### Applying mathematical operations on elements

- [`count()`](count()-5rrw2.md)
- [`count()`](count()-5hb52.md)
- [`count()`](count()-b8ct.md)
- [`max()`](max().md)
- [`max(by:)`](max(by_)~05d9c8.md)
- [`min()`](min().md)
