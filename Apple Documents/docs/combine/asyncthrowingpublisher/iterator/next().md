---
title: "next()"
path: /documentation/combine/asyncthrowingpublisher/iterator/next()
url: https://developer.apple.com/documentation/combine/asyncthrowingpublisher/iterator/next()
kind: method
module: Combine
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# next()

*Instance Method*

Produces the next element in the prefix sequence.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
mutating func next() async throws -> P.Output?
```

## Return Value

The next published element, or nil if the publisher finishes normally. If the publisher terminates with an error, the call point receives the error as a `throw`.
