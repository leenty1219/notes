---
title: "allSatisfy(_:)"
path: /documentation/combine/publishers/sequence/allsatisfy(_:)
url: https://developer.apple.com/documentation/combine/publishers/sequence/allsatisfy(_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# allSatisfy(_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func allSatisfy(_ predicate: (Publishers.Sequence<Elements, Failure>.Output) -> Bool) -> Result<Bool, Failure>.Publisher
```

## See Also

### Applying matching criteria to elements

- [`contains(_:)`](contains(__)~6f3567.md)
- [`contains(where:)`](contains(where_)~646c7d.md)
- [`tryContains(where:)`](trycontains(where_)~87e183.md)
- [`tryAllSatisfy(_:)`](tryallsatisfy(__)~24c15c.md)
