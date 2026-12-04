---
title: "append(_:)"
path: /documentation/combine/just/append(_:)-7sxlu
url: https://developer.apple.com/documentation/combine/just/append(_:)-7sxlu
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# append(_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func append<S>(_ elements: S) -> Publishers.Sequence<[Output], Just<Output>.Failure> where Output == S.Element, S : Sequence
```

## See Also

### Applying sequence operations to elements

- [`dropFirst(_:)`](dropfirst(__)~dcd204.md)
- [`drop(while:)`](drop(while_)~ca523a.md)
- [`append(_:)`](append(__)-7eyqj~7c605d.md)
- [`prepend(_:)`](prepend(__)-39e57~20c1d5.md)
- [`prepend(_:)`](prepend(__)-7fg73~0c6f37.md)
- [`prefix(_:)`](prefix(__)~0c90e3.md)
- [`prefix(while:)`](prefix(while_)~c1b423.md)
