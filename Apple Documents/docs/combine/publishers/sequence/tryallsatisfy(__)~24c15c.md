---
title: "tryAllSatisfy(_:)"
path: /documentation/combine/publishers/sequence/tryallsatisfy(_:)
url: https://developer.apple.com/documentation/combine/publishers/sequence/tryallsatisfy(_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# tryAllSatisfy(_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func tryAllSatisfy(_ predicate: (Publishers.Sequence<Elements, Failure>.Output) throws -> Bool) -> Result<Bool, any Error>.Publisher
```

## See Also

### Applying matching criteria to elements

- [`contains(_:)`](contains(__)~6f3567.md)
- [`contains(where:)`](contains(where_)~646c7d.md)
- [`tryContains(where:)`](trycontains(where_)~87e183.md)
- [`allSatisfy(_:)`](allsatisfy(__)~9bf685.md)
