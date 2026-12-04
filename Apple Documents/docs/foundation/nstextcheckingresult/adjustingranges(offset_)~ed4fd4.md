---
title: "adjustingRanges(offset:)"
path: /documentation/foundation/nstextcheckingresult/adjustingranges(offset:)
url: https://developer.apple.com/documentation/foundation/nstextcheckingresult/adjustingranges(offset:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# adjustingRanges(offset:)

*Instance Method*

Returns a new text checking result after adjusting the ranges as specified by the offset.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func adjustingRanges(offset: Int) -> NSTextCheckingResult
```

## Parameters

- `offset`: The amount the ranges are adjusted.

## Return Value

A new `NSTextCheckingResult` instance with the adjusted range or ranges.
