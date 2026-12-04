---
title: "init(_:)"
path: /documentation/combine/publishers/mergemany/init(_:)-1hsqd
url: https://developer.apple.com/documentation/combine/publishers/mergemany/init(_:)-1hsqd
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(_:)

*Initializer*

Creates a publisher created by applying the merge function to an arbitrary number of upstream publishers.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(_ upstream: Upstream...)
```

## Parameters

- `upstream`: A variadic parameter containing zero or more publishers to merge with this publisher.

## See Also

### Creating a merge many publisher

- [`init(_:)`](init(__)-3hrmo~4bc237.md) — Creates a publisher created by applying the merge function to a sequence of upstream publishers.
