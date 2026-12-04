---
title: "setFailureType(to:)"
path: /documentation/combine/publishers/sequence/setfailuretype(to:)
url: https://developer.apple.com/documentation/combine/publishers/sequence/setfailuretype(to:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# setFailureType(to:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func setFailureType<E>(to error: E.Type) -> Publishers.Sequence<Elements, E> where E : Error
```

## See Also

### Mapping elements

- [`map(_:)`](map(__)~d86dda.md)
- [`scan(_:_:)`](scan(____)~29fb9b.md)
- [`replaceNil(with:)`](replacenil(with_)~e6414f.md)
