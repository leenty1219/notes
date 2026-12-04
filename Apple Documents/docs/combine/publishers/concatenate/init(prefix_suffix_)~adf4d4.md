---
title: "init(prefix:suffix:)"
path: /documentation/combine/publishers/concatenate/init(prefix:suffix:)
url: https://developer.apple.com/documentation/combine/publishers/concatenate/init(prefix:suffix:)
kind: init
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(prefix:suffix:)

*Initializer*

Creates a publisher that emits all of one publisher’s elements before those from another publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(prefix: Prefix, suffix: Suffix)
```

## Parameters

- `prefix`: The publisher to republish, in its entirety, before republishing elements from `suffix`.
- `suffix`: The publisher to republish only after `prefix` finishes.
