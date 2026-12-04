---
title: "scan(_:_:)"
path: /documentation/combine/just/scan(_:_:)
url: https://developer.apple.com/documentation/combine/just/scan(_:_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# scan(_:_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func scan<T>(_ initialResult: T, _ nextPartialResult: (T, Output) -> T) -> Result<T, Just<Output>.Failure>.Publisher
```

## See Also

### Mapping elements

- [`map(_:)`](map(__)~d86dda.md)
- [`tryMap(_:)`](trymap(__)~008ea3.md)
- [`mapError(_:)`](maperror(__)~758f7d.md)
- [`tryScan(_:_:)`](tryscan(____)~60e7ec.md)
- [`setFailureType(to:)`](setfailuretype(to_)~5ac4f4.md)
