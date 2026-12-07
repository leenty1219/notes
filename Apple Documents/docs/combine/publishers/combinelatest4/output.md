---
title: "Publishers.CombineLatest4.Output"
path: /documentation/combine/publishers/combinelatest4/output
url: https://developer.apple.com/documentation/combine/publishers/combinelatest4/output
kind: typealias
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.CombineLatest4.Output

*Type Alias*

The kind of values published by this publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias Output = (A.Output, B.Output, C.Output, D.Output)
```

## Discussion

This publisher produces four-element tuples of the upstream publishers’ output types.

## See Also

### Declaring supporting types

- [`Publishers.CombineLatest4.Failure`](failure.md) — The kind of errors this publisher might publish.
