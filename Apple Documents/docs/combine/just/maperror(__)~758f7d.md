---
title: "mapError(_:)"
path: /documentation/combine/just/maperror(_:)
url: https://developer.apple.com/documentation/combine/just/maperror(_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# mapError(_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func mapError<E>(_ transform: (Just<Output>.Failure) -> E) -> Result<Output, E>.Publisher where E : Error
```

## See Also

### Mapping elements

- [`map(_:)`](map(__)~d86dda.md)
- [`tryMap(_:)`](trymap(__)~008ea3.md)
- [`scan(_:_:)`](scan(____)~29fb9b.md)
- [`tryScan(_:_:)`](tryscan(____)~60e7ec.md)
- [`setFailureType(to:)`](setfailuretype(to_)~5ac4f4.md)
