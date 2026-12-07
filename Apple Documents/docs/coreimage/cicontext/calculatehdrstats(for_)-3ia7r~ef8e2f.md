---
title: "calculateHDRStats(for:)"
path: /documentation/coreimage/cicontext/calculatehdrstats(for:)-3ia7r
url: https://developer.apple.com/documentation/coreimage/cicontext/calculatehdrstats(for:)-3ia7r
kind: method
module: Core Image
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# calculateHDRStats(for:)

*Instance Method*

Given a Core Graphics image, use the receiving Core Image context to calculate its HDR statistics (content headroom and content average light level) and then return a new Core Graphics image that has the calculated values.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func calculateHDRStats(for cgimage: CGImage) -> CGImage
```

## Parameters

- `cgimage`: An immutable `CGImage` for which to calculate statistics.

## Return Value

 Returns a new `CGImage` instance that has the calculated statistics attached.
