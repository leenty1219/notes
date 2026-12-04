---
title: "output(in:)"
path: /documentation/combine/just/output(in:)
url: https://developer.apple.com/documentation/combine/just/output(in:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# output(in:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func output<R>(in range: R) -> Optional<Output>.Publisher where R : RangeExpression, R.Bound == Int
```

## See Also

### Selecting specific elements

- [`first()`](first().md)
- [`first(where:)`](first(where_)~3ff63b.md)
- [`last()`](last().md)
- [`last(where:)`](last(where_)~abb9e2.md)
- [`output(at:)`](output(at_)~3faadc.md)
