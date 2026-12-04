---
title: "Publishers.Zip3.Output"
path: /documentation/combine/publishers/zip3/output
url: https://developer.apple.com/documentation/combine/publishers/zip3/output
kind: typealias
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.Zip3.Output

*Type Alias*

The kind of values published by this publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias Output = (A.Output, B.Output, C.Output)
```

## Discussion

This publisher produces three-element tuples, whose members’ types correspond to the types produced by the upstream publishers.

## See Also

### Declaring supporting types

- [`Publishers.Zip3.Failure`](failure.md) — The kind of errors this publisher might publish.
