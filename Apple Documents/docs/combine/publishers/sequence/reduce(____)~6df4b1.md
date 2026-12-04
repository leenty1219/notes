---
title: "reduce(_:_:)"
path: /documentation/combine/publishers/sequence/reduce(_:_:)
url: https://developer.apple.com/documentation/combine/publishers/sequence/reduce(_:_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# reduce(_:_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func reduce<T>(_ initialResult: T, _ nextPartialResult: @escaping (T, Publishers.Sequence<Elements, Failure>.Output) -> T) -> Result<T, Failure>.Publisher
```

## See Also

### Reducing elements

- [`collect()`](collect().md)
- [`ignoreOutput()`](ignoreoutput().md)
- [`tryReduce(_:_:)`](tryreduce(____)~f11046.md)
