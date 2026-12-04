---
title: "tryReduce(_:_:)"
path: /documentation/combine/publishers/sequence/tryreduce(_:_:)
url: https://developer.apple.com/documentation/combine/publishers/sequence/tryreduce(_:_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# tryReduce(_:_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func tryReduce<T>(_ initialResult: T, _ nextPartialResult: @escaping (T, Publishers.Sequence<Elements, Failure>.Output) throws -> T) -> Result<T, any Error>.Publisher
```

## See Also

### Reducing elements

- [`collect()`](collect().md)
- [`ignoreOutput()`](ignoreoutput().md)
- [`reduce(_:_:)`](reduce(____)~6df4b1.md)
