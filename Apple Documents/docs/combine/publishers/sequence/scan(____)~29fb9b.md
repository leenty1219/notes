---
title: "scan(_:_:)"
path: /documentation/combine/publishers/sequence/scan(_:_:)
url: https://developer.apple.com/documentation/combine/publishers/sequence/scan(_:_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# scan(_:_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func scan<T>(_ initialResult: T, _ nextPartialResult: @escaping (T, Publishers.Sequence<Elements, Failure>.Output) -> T) -> Publishers.Sequence<[T], Failure>
```

## See Also

### Mapping elements

- [`map(_:)`](map(__)~d86dda.md)
- [`setFailureType(to:)`](setfailuretype(to_)~5ac4f4.md)
- [`replaceNil(with:)`](replacenil(with_)~e6414f.md)
