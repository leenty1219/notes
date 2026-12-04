---
title: "distance(to:)"
path: /documentation/corefoundation/cgfloat-swift.struct/distance(to:)
url: https://developer.apple.com/documentation/corefoundation/cgfloat-swift.struct/distance(to:)
kind: method
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS, watchOS 1.0+"
---

# distance(to:)

*Instance Method*

Returns a stride `x` such that `self.advanced(by: x)` approximates `other`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS, watchOS 1.0+

```swift
func distance(to other: CGFloat) -> CGFloat
```

## Discussion

Complexity: O(1).
