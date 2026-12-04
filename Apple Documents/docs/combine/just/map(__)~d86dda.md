---
title: "map(_:)"
path: /documentation/combine/just/map(_:)
url: https://developer.apple.com/documentation/combine/just/map(_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# map(_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func map<T>(_ transform: (Output) -> T) -> Just<T>
```

## See Also

### Mapping elements

- [`tryMap(_:)`](trymap(__)~008ea3.md)
- [`mapError(_:)`](maperror(__)~758f7d.md)
- [`scan(_:_:)`](scan(____)~29fb9b.md)
- [`tryScan(_:_:)`](tryscan(____)~60e7ec.md)
- [`setFailureType(to:)`](setfailuretype(to_)~5ac4f4.md)
