---
title: "getValue(_:size:)"
path: /documentation/foundation/nsvalue/getvalue(_:size:)
url: https://developer.apple.com/documentation/foundation/nsvalue/getvalue(_:size:)
kind: method
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# getValue(_:size:)

*Instance Method*

Copies the value into the specified buffer.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
func getValue(_ value: UnsafeMutableRawPointer, size: Int)
```

## Parameters

- `value`: A buffer into which to copy the value. The buffer must be large enough to hold the value.
- `size`: The number of bytes to copy.
