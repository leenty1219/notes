---
title: "copyBytes(to:from:)"
path: /documentation/dispatch/dispatchdata/copybytes(to:from:)-7zz4y
url: https://developer.apple.com/documentation/dispatch/dispatchdata/copybytes(to:from:)-7zz4y
kind: method
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# copyBytes(to:from:)

*Instance Method*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func copyBytes<DestinationType>(to buffer: UnsafeMutableBufferPointer<DestinationType>, from range: Range<DispatchData.Index>? = nil) -> Int
```

## See Also

### Copying Bytes

- [`copyBytes(to:count:)`](copybytes(to_count_)-3j0qx~46a131.md)
- [`copyBytes(to:from:)`](copybytes(to_from_)-60yai~b74793.md)
