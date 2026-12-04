---
title: "createSubject"
path: /documentation/combine/publishers/multicast/createsubject
url: https://developer.apple.com/documentation/combine/publishers/multicast/createsubject
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# createSubject

*Instance Property*

A closure that returns a subject each time a subscriber attaches to the multicast publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
final let createSubject: () -> SubjectType
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives its elements.
