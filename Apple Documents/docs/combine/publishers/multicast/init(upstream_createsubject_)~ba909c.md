---
title: "init(upstream:createSubject:)"
path: /documentation/combine/publishers/multicast/init(upstream:createsubject:)
url: https://developer.apple.com/documentation/combine/publishers/multicast/init(upstream:createsubject:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(upstream:createSubject:)

*Initializer*

Creates a multicast publisher that applies a closure to create a subject that delivers elements to subscribers.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(upstream: Upstream, createSubject: @escaping () -> SubjectType)
```

## Parameters

- `createSubject`: A closure that returns a [`Subject`](../../subject.md) each time a subscriber attaches to the multicast publisher.
