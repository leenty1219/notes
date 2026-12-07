---
title: "last(where:)"
path: /documentation/combine/just/last(where:)
url: https://developer.apple.com/documentation/combine/just/last(where:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# last(where:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func last(where predicate: (Output) -> Bool) -> Optional<Output>.Publisher
```

## See Also

### Selecting specific elements

- [`first()`](first().md)
- [`first(where:)`](first(where_)~3ff63b.md)
- [`last()`](last().md)
- [`output(at:)`](output(at_)~3faadc.md)
- [`output(in:)`](output(in_)~4198fc.md)
