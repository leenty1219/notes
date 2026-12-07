---
title: "map(_:)"
path: /documentation/combine/publishers/sequence/map(_:)
url: https://developer.apple.com/documentation/combine/publishers/sequence/map(_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# map(_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func map<T>(_ transform: (Elements.Element) -> T) -> Publishers.Sequence<[T], Failure>
```

## See Also

### Mapping elements

- [`scan(_:_:)`](scan(____)~29fb9b.md)
- [`setFailureType(to:)`](setfailuretype(to_)~5ac4f4.md)
- [`replaceNil(with:)`](replacenil(with_)~e6414f.md)
