---
title: "first(where:)"
path: /documentation/combine/publishers/sequence/first(where:)
url: https://developer.apple.com/documentation/combine/publishers/sequence/first(where:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# first(where:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func first(where predicate: (Publishers.Sequence<Elements, Failure>.Output) -> Bool) -> Optional<Publishers.Sequence<Elements, Failure>.Output>.Publisher
```

## See Also

### Selecting specific elements

- [`first()`](first().md)
- [`last()`](last().md)
- [`last(where:)`](last(where_)~abb9e2.md)
- [`output(at:)`](output(at_)-3r7zo~14d55f.md)
- [`output(at:)`](output(at_)-9kto7~c39a47.md)
- [`output(in:)`](output(in_)-6g2zc~4fb448.md)
- [`output(in:)`](output(in_)-8l6yw~5be50c.md)
