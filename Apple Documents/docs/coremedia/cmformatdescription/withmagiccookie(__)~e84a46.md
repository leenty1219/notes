---
title: "withMagicCookie(_:)"
path: /documentation/coremedia/cmformatdescription/withmagiccookie(_:)
url: https://developer.apple.com/documentation/coremedia/cmformatdescription/withmagiccookie(_:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# withMagicCookie(_:)

*Instance Method*

Returns the magic cookie.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func withMagicCookie<R>(_ body: (UnsafeRawBufferPointer?) throws -> R) rethrows -> R
```

## Parameters

- `body`: A pointer to the magic cookie in the audio format description.
