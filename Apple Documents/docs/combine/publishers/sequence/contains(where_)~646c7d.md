---
title: "contains(where:)"
path: /documentation/combine/publishers/sequence/contains(where:)
url: https://developer.apple.com/documentation/combine/publishers/sequence/contains(where:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# contains(where:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func contains(where predicate: (Publishers.Sequence<Elements, Failure>.Output) -> Bool) -> Result<Bool, Failure>.Publisher
```

## See Also

### Applying matching criteria to elements

- [`contains(_:)`](contains(__)~6f3567.md)
- [`tryContains(where:)`](trycontains(where_)~87e183.md)
- [`allSatisfy(_:)`](allsatisfy(__)~9bf685.md)
- [`tryAllSatisfy(_:)`](tryallsatisfy(__)~24c15c.md)
