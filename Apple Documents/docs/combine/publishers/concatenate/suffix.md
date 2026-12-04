---
title: "suffix"
path: /documentation/combine/publishers/concatenate/suffix
url: https://developer.apple.com/documentation/combine/publishers/concatenate/suffix
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# suffix

*Instance Property*

The publisher to republish only after `prefix` finishes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let suffix: Suffix
```

## See Also

### Inspecting publisher properties

- [`prefix`](prefix.md) — The publisher to republish, in its entirety, before republishing elements from `suffix`.
