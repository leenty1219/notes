---
title: "collect()"
path: /documentation/combine/publishers/sequence/collect()
url: https://developer.apple.com/documentation/combine/publishers/sequence/collect()
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# collect()

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func collect() -> Result<[Publishers.Sequence<Elements, Failure>.Output], Failure>.Publisher
```

## See Also

### Reducing elements

- [`ignoreOutput()`](ignoreoutput().md)
- [`reduce(_:_:)`](reduce(____)~6df4b1.md)
- [`tryReduce(_:_:)`](tryreduce(____)~f11046.md)
