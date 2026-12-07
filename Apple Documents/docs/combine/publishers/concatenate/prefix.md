---
title: "prefix"
path: /documentation/combine/publishers/concatenate/prefix
url: https://developer.apple.com/documentation/combine/publishers/concatenate/prefix
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# prefix

*Instance Property*

The publisher to republish, in its entirety, before republishing elements from `suffix`.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let prefix: Prefix
```

## See Also

### Inspecting publisher properties

- [`suffix`](suffix.md) — The publisher to republish only after `prefix` finishes.
