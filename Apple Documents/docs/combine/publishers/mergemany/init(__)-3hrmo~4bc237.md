---
title: "init(_:)"
path: /documentation/combine/publishers/mergemany/init(_:)-3hrmo
url: https://developer.apple.com/documentation/combine/publishers/mergemany/init(_:)-3hrmo
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(_:)

*Initializer*

Creates a publisher created by applying the merge function to a sequence of upstream publishers.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init<S>(_ upstream: S) where Upstream == S.Element, S : Sequence
```

## Parameters

- `upstream`: A sequence containing zero or more publishers to merge with this publisher.

## See Also

### Creating a merge many publisher

- [`init(_:)`](init(__)-1hsqd~2cbe8f.md) — Creates a publisher created by applying the merge function to an arbitrary number of upstream publishers.
