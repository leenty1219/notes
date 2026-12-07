---
title: "last(where:)"
path: /documentation/combine/publishers/sequence/last(where:)
url: https://developer.apple.com/documentation/combine/publishers/sequence/last(where:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# last(where:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func last(where predicate: (Publishers.Sequence<Elements, Failure>.Output) -> Bool) -> Optional<Publishers.Sequence<Elements, Failure>.Output>.Publisher
```

## See Also

### Selecting specific elements

- [`first()`](first().md)
- [`first(where:)`](first(where_)~3ff63b.md)
- [`last()`](last().md)
- [`output(at:)`](output(at_)-3r7zo~14d55f.md)
- [`output(at:)`](output(at_)-9kto7~c39a47.md)
- [`output(in:)`](output(in_)-6g2zc~4fb448.md)
- [`output(in:)`](output(in_)-8l6yw~5be50c.md)
