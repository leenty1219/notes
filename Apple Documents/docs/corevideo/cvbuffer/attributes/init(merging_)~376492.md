---
title: "init(merging:)"
path: /documentation/corevideo/cvbuffer/attributes/init(merging:)
url: https://developer.apple.com/documentation/corevideo/cvbuffer/attributes/init(merging:)
kind: init
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(merging:)

*Initializer*

Resolve multiple attribute specifications into a single instance.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init?(merging values: [CVBuffer.Attributes])
```

## Discussion

This is useful when you need to resolve multiple requirements between different potential clients of a buffer.
