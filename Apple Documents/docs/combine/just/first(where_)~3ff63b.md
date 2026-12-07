---
title: "first(where:)"
path: /documentation/combine/just/first(where:)
url: https://developer.apple.com/documentation/combine/just/first(where:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# first(where:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func first(where predicate: (Output) -> Bool) -> Optional<Output>.Publisher
```

## See Also

### Selecting specific elements

- [`first()`](first().md)
- [`last()`](last().md)
- [`last(where:)`](last(where_)~abb9e2.md)
- [`output(at:)`](output(at_)~3faadc.md)
- [`output(in:)`](output(in_)~4198fc.md)
