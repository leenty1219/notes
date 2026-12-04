---
title: "init(createPublisher:)"
path: /documentation/combine/deferred/init(createpublisher:)
url: https://developer.apple.com/documentation/combine/deferred/init(createpublisher:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(createPublisher:)

*Initializer*

Creates a deferred publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(createPublisher: @escaping () -> DeferredPublisher)
```

## Parameters

- `createPublisher`: The closure to execute when calling `subscribe(_:)`.
